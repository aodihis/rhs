#[cfg(feature = "test-keys")]
use std::{fs, path::PathBuf};

use age::secrecy::{ExposeSecret, SecretString};
use anyhow::{Context, Result, bail};

const SERVICE: &str = "rhs";

const UNAVAILABLE: &str =
    "cannot use the OS keychain. Use a passphrase environment: `rhs env add NAME`";

/// Holds the private keys of open environments.
pub trait KeyStore {
    fn save(&self, account: &str, key: &SecretString) -> Result<()>;

    fn load(&self, account: &str) -> Result<SecretString>;
}

/// The keychain of the operating system.
pub struct Keychain;

impl KeyStore for Keychain {
    fn save(&self, account: &str, key: &SecretString) -> Result<()> {
        keyring::Entry::new(SERVICE, account)
            .and_then(|entry| entry.set_password(key.expose_secret()))
            .context(UNAVAILABLE)
    }

    fn load(&self, account: &str) -> Result<SecretString> {
        match keyring::Entry::new(SERVICE, account).and_then(|entry| entry.get_password()) {
            Ok(key) => Ok(key.into()),
            Err(keyring::Error::NoEntry) => {
                bail!("the key of this environment is not in this machine's keychain")
            }
            Err(error) => Err(error).context(UNAVAILABLE),
        }
    }
}

/// Keeps keys as plain files, standing in for the keychain in tests.
#[cfg(feature = "test-keys")]
pub struct FileKeys(pub PathBuf);

#[cfg(feature = "test-keys")]
impl KeyStore for FileKeys {
    fn save(&self, account: &str, key: &SecretString) -> Result<()> {
        let path = self.0.join(account);

        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }

        fs::write(path, key.expose_secret())?;

        Ok(())
    }

    fn load(&self, account: &str) -> Result<SecretString> {
        Ok(fs::read_to_string(self.0.join(account))?.into())
    }
}
