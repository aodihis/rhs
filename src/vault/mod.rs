pub mod bundle;
mod crypto;
mod keys;

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use age::secrecy::{ExposeSecret, SecretString};
use anyhow::{Context, Result, bail};
use directories::ProjectDirs;
use rusqlite::{Connection, OptionalExtension, params};

pub use crypto::{check_public_key, generate_key};
#[cfg(feature = "test-keys")]
pub use keys::FileKeys;
pub use keys::{KeyStore, Keychain};

pub const DEFAULT_ENVIRONMENT: &str = "dev";

const SCHEMA: &str = "
    PRAGMA secure_delete = ON;
    CREATE TABLE IF NOT EXISTS projects (id TEXT PRIMARY KEY, name TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS folders (
        project TEXT NOT NULL, path TEXT NOT NULL, PRIMARY KEY (project, path)
    );
    CREATE TABLE IF NOT EXISTS environments (
        project TEXT NOT NULL, name TEXT NOT NULL, public_key TEXT NOT NULL, locked_key BLOB,
        PRIMARY KEY (project, name)
    );
    CREATE TABLE IF NOT EXISTS secrets (
        project TEXT NOT NULL, environment TEXT NOT NULL, name TEXT NOT NULL, value BLOB NOT NULL,
        PRIMARY KEY (project, environment, name)
    );
";

pub type Secrets = Vec<(String, SecretString)>;

pub enum Protection {
    Open,
    Locked(SecretString),
}

/// The encrypted store of every project's secrets.
pub struct Vault {
    database: Connection,
    keys: Box<dyn KeyStore>,
}

impl Vault {
    /// Opens the vault in the user's data folder, readable by the owner only.
    pub fn open_default() -> Result<Self> {
        let directories = ProjectDirs::from("", "", "rhs").context("no home folder")?;
        let folder = directories.data_dir();
        fs::create_dir_all(folder)?;
        restrict(folder, 0o700)?;
        let path = folder.join("vault.db");
        let vault = Self::open(&path, default_keys())?;
        restrict(&path, 0o600)?;

        Ok(vault)
    }

    pub fn open(path: &Path, keys: Box<dyn KeyStore>) -> Result<Self> {
        let database = Connection::open(path)?;
        database.execute_batch(SCHEMA)?;

        Ok(Self { database, keys })
    }

    pub fn project_name(&self, project: &str) -> Result<Option<String>> {
        let sql = "SELECT name FROM projects WHERE id = ?1";

        Ok(self
            .database
            .query_row(sql, [project], |row| row.get(0))
            .optional()?)
    }

    pub fn create_project(&self, project: &str, name: &str) -> Result<()> {
        self.database.execute(
            "INSERT INTO projects (id, name) VALUES (?1, ?2)",
            [project, name],
        )?;

        Ok(())
    }

    pub fn has_folder(&self, project: &str, path: &str) -> Result<bool> {
        let sql = "SELECT 1 FROM folders WHERE project = ?1 AND path = ?2";

        Ok(self.database.prepare(sql)?.exists([project, path])?)
    }

    pub fn add_folder(&self, project: &str, path: &str) -> Result<()> {
        self.database.execute(
            "INSERT OR IGNORE INTO folders (project, path) VALUES (?1, ?2)",
            [project, path],
        )?;

        Ok(())
    }

    pub fn environments(&self, project: &str) -> Result<Vec<String>> {
        let sql = "SELECT name FROM environments WHERE project = ?1 ORDER BY name";
        let mut statement = self.database.prepare(sql)?;
        let names = statement.query_map([project], |row| row.get(0))?;

        Ok(names.collect::<rusqlite::Result<_>>()?)
    }

    pub fn check_new_environment(&self, project: &str, name: &str) -> Result<()> {
        let valid = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_".contains(c);

        if name.is_empty() || !name.chars().all(valid) {
            bail!("an environment name uses a-z, 0-9, - and _");
        }

        if self
            .environments(project)?
            .iter()
            .any(|found| found == name)
        {
            bail!("environment `{name}` already exists");
        }

        Ok(())
    }

    pub fn require_environment(&self, project: &str, name: &str) -> Result<()> {
        self.environment(project, name)?;

        Ok(())
    }

    pub fn add_environment(&self, project: &str, name: &str, protection: Protection) -> Result<()> {
        self.check_new_environment(project, name)?;
        let (key, public_key) = crypto::generate_key();

        let locked_key = match &protection {
            Protection::Open => None,
            Protection::Locked(passphrase) => Some(crypto::lock_key(&key, passphrase)?),
        };

        let transaction = self.database.unchecked_transaction()?;

        transaction.execute(
            "INSERT INTO environments (project, name, public_key, locked_key)
             VALUES (?1, ?2, ?3, ?4)",
            params![project, name, public_key, locked_key],
        )?;

        if matches!(protection, Protection::Open) {
            self.keys.save(&account(project, name), &key)?;
        }

        transaction.commit()?;

        Ok(())
    }

    pub fn is_locked(&self, project: &str, environment: &str) -> Result<bool> {
        Ok(self.environment(project, environment)?.1.is_some())
    }

    /// Stores a value. Only the public key is needed, so no passphrase is asked.
    pub fn set(
        &self,
        project: &str,
        environment: &str,
        name: &str,
        value: &SecretString,
    ) -> Result<()> {
        validate_name(name)?;
        let value = value.expose_secret();
        validate_value(value)?;

        let (public_key, _) = self.environment(project, environment)?;

        let encrypted = if value.is_empty() {
            Vec::new()
        } else {
            crypto::encrypt(&public_key, value.as_bytes())?
        };

        self.database.execute(
            "INSERT OR REPLACE INTO secrets (project, environment, name, value)
             VALUES (?1, ?2, ?3, ?4)",
            params![project, environment, name, encrypted],
        )?;

        Ok(())
    }

    pub fn unset(&self, project: &str, environment: &str, name: &str) -> Result<bool> {
        self.require_environment(project, environment)?;
        let sql = "DELETE FROM secrets WHERE project = ?1 AND environment = ?2 AND name = ?3";

        Ok(self.database.execute(sql, [project, environment, name])? > 0)
    }

    pub fn names(&self, project: &str, environment: &str) -> Result<Vec<String>> {
        let sql = "SELECT name FROM secrets WHERE project = ?1 AND environment = ?2 ORDER BY name";
        let mut statement = self.database.prepare(sql)?;
        let names = statement.query_map([project, environment], |row| row.get(0))?;

        Ok(names.collect::<rusqlite::Result<_>>()?)
    }

    /// Returns the names stored with an empty value, without needing a key.
    pub fn empty_names(&self, project: &str, environment: &str) -> Result<HashSet<String>> {
        let sql = "SELECT name FROM secrets
                   WHERE project = ?1 AND environment = ?2 AND length(value) = 0";

        let mut statement = self.database.prepare(sql)?;
        let names = statement.query_map([project, environment], |row| row.get(0))?;

        Ok(names.collect::<rusqlite::Result<_>>()?)
    }

    /// Decrypts an environment. A locked one needs its passphrase.
    pub fn secrets(
        &self,
        project: &str,
        environment: &str,
        passphrase: Option<&SecretString>,
    ) -> Result<Secrets> {
        let key = match self.environment(project, environment)?.1 {
            Some(locked_key) => {
                let passphrase = passphrase.context("this environment needs its passphrase")?;

                crypto::unlock_key(&locked_key, passphrase)?
            }
            None => self.keys.load(&account(project, environment))?,
        };

        let sql = "SELECT name, value FROM secrets
                   WHERE project = ?1 AND environment = ?2 ORDER BY name";

        let mut statement = self.database.prepare(sql)?;

        let rows = statement.query_map([project, environment], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
        })?;

        rows.map(|row| {
            let (name, encrypted) = row?;

            let value = if encrypted.is_empty() {
                String::new()
            } else {
                String::from_utf8(crypto::decrypt(&key, &encrypted)?)?
            };

            Ok((name, value.into()))
        })
        .collect()
    }

    fn environment(&self, project: &str, name: &str) -> Result<(String, Option<Vec<u8>>)> {
        let sql =
            "SELECT public_key, locked_key FROM environments WHERE project = ?1 AND name = ?2";

        self.database
            .query_row(sql, [project, name], |row| Ok((row.get(0)?, row.get(1)?)))
            .optional()?
            .with_context(|| format!("no environment `{name}`. Add it: `rhs env add {name}`"))
    }
}

pub fn validate_name(name: &str) -> Result<()> {
    let mut chars = name.chars();

    let starts = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');

    if !starts || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
        bail!("`{name}` is not a valid variable name");
    }

    Ok(())
}

pub fn validate_value(value: &str) -> Result<()> {
    if value.contains('\0') {
        bail!("a value cannot contain a null byte");
    }

    Ok(())
}

#[cfg(not(feature = "test-keys"))]
fn default_keys() -> Box<dyn KeyStore> {
    Box::new(Keychain)
}

/// Uses the keychain, unless `RHS_TEST_KEYS` names a folder for the keys.
#[cfg(feature = "test-keys")]
fn default_keys() -> Box<dyn KeyStore> {
    match std::env::var_os("RHS_TEST_KEYS") {
        Some(folder) => Box::new(FileKeys(folder.into())),
        None => Box::new(Keychain),
    }
}

fn account(project: &str, environment: &str) -> String {
    format!("{project}/{environment}")
}

#[cfg(unix)]
fn restrict(path: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(mode))?;

    Ok(())
}

#[cfg(not(unix))]
fn restrict(_path: &Path, _mode: u32) -> Result<()> {
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use age::secrecy::{ExposeSecret, SecretString};
    use anyhow::{Context, Result};
    use tempfile::TempDir;

    use super::{KeyStore, Protection, Vault};

    #[derive(Default)]
    struct MemoryKeys(RefCell<HashMap<String, String>>);

    impl KeyStore for MemoryKeys {
        fn save(&self, account: &str, key: &SecretString) -> Result<()> {
            let key = key.expose_secret().to_string();
            self.0.borrow_mut().insert(account.into(), key);

            Ok(())
        }

        fn load(&self, account: &str) -> Result<SecretString> {
            let key = self.0.borrow().get(account).cloned().context("no key")?;

            Ok(key.into())
        }
    }

    /// A vault in a temporary folder with project `p` and an open `dev` environment.
    pub fn vault() -> (TempDir, Vault) {
        let folder = TempDir::new().unwrap();
        let path = folder.path().join("vault.db");
        let vault = Vault::open(&path, Box::new(MemoryKeys::default())).unwrap();
        vault.create_project("p", "shop").unwrap();
        vault.add_environment("p", "dev", Protection::Open).unwrap();

        (folder, vault)
    }

    #[test]
    fn returns_stored_values_without_keeping_plaintext() {
        let (folder, vault) = vault();

        vault
            .set("p", "dev", "TOKEN", &"plain-marker".into())
            .unwrap();

        let secrets = vault.secrets("p", "dev", None).unwrap();
        let bytes = std::fs::read(folder.path().join("vault.db")).unwrap();

        assert_eq!(secrets[0].1.expose_secret(), "plain-marker");
        assert!(!bytes.windows(12).any(|window| window == b"plain-marker"));
    }

    #[test]
    fn requires_the_passphrase_of_a_locked_environment() {
        let (_folder, vault) = vault();
        let passphrase: SecretString = "correct horse".into();
        let protection = Protection::Locked(passphrase.clone());
        vault.add_environment("p", "prod", protection).unwrap();
        vault.set("p", "prod", "TOKEN", &"live".into()).unwrap();

        assert!(vault.secrets("p", "prod", None).is_err());
        assert!(vault.secrets("p", "prod", Some(&"wrong".into())).is_err());

        let secrets = vault.secrets("p", "prod", Some(&passphrase)).unwrap();

        assert_eq!(secrets[0].1.expose_secret(), "live");
    }

    #[test]
    fn keeps_the_key_of_an_existing_environment() {
        let (_folder, vault) = vault();
        vault.set("p", "dev", "TOKEN", &"value".into()).unwrap();

        assert!(vault.add_environment("p", "dev", Protection::Open).is_err());
        assert!(vault.secrets("p", "dev", None).is_ok());
    }

    #[test]
    fn rejects_unusable_names_and_values() {
        let (_folder, vault) = vault();

        for name in ["", "1A", "A-B", "A=B"] {
            assert!(
                vault.set("p", "dev", name, &"value".into()).is_err(),
                "{name}"
            );
        }

        assert!(vault.set("p", "dev", "A", &"a\0b".into()).is_err());
        assert!(vault.set("p", "missing", "A", &"value".into()).is_err());
    }
}
