use std::collections::HashSet;
use std::fs;
use std::path::Path;

use age::secrecy::{ExposeSecret, SecretString};
use rhs::dotenv;
use rhs::project::Project;
use rhs::vault::{FileKeys, Protection, Secrets, Vault, bundle, generate_key};
use tempfile::TempDir;

fn open(data: &Path) -> Vault {
    let keys = Box::new(FileKeys(data.join("keys")));

    Vault::open(&data.join("vault.db"), keys).unwrap()
}

fn vault_with_project(data: &Path) -> Vault {
    let vault = open(data);
    vault.create_project("p", "shop").unwrap();
    vault.add_environment("p", "dev", Protection::Open).unwrap();

    vault
}

fn exposed(secrets: &Secrets) -> Vec<(&str, &str)> {
    secrets
        .iter()
        .map(|(name, value)| (name.as_str(), value.expose_secret()))
        .collect()
}

#[test]
fn a_registered_project_keeps_its_keys_after_reopening() {
    let data = TempDir::new().unwrap();
    let folder = TempDir::new().unwrap();
    let nested = folder.path().join("src");
    fs::create_dir(&nested).unwrap();

    {
        let vault = open(data.path());
        let project = Project::new(folder.path()).unwrap();
        project.write().unwrap();
        project.register(&vault).unwrap();
        vault
            .add_environment(&project.id, "dev", Protection::Open)
            .unwrap();
        vault
            .set(&project.id, "dev", "TOKEN", &"value".into())
            .unwrap();
    }

    let vault = open(data.path());
    let project = Project::find(&nested).unwrap().unwrap();

    project.trust(&vault, |_| Ok(false)).unwrap();
    let secrets = vault.secrets(&project.id, "dev", None).unwrap();

    assert_eq!(exposed(&secrets), [("TOKEN", "value")]);
}

#[test]
fn environments_and_projects_do_not_share_values() {
    let data = TempDir::new().unwrap();
    let vault = vault_with_project(data.path());
    vault
        .add_environment("p", "test", Protection::Open)
        .unwrap();
    vault.create_project("other", "blog").unwrap();
    vault
        .add_environment("other", "dev", Protection::Open)
        .unwrap();

    for (project, environment) in [("p", "dev"), ("p", "test"), ("other", "dev")] {
        let value = format!("{project}-{environment}").into();
        vault.set(project, environment, "TOKEN", &value).unwrap();
    }

    assert!(vault.unset("p", "test", "TOKEN").unwrap());

    for (project, environment) in [("p", "dev"), ("other", "dev")] {
        let secrets = vault.secrets(project, environment, None).unwrap();
        let value = format!("{project}-{environment}");

        assert_eq!(exposed(&secrets), [("TOKEN", value.as_str())]);
    }

    assert!(vault.secrets("p", "test", None).unwrap().is_empty());
}

#[test]
fn moves_dotenv_values_into_the_vault() {
    let data = TempDir::new().unwrap();
    let vault = vault_with_project(data.path());
    let file = data.path().join(".env");
    let text = "# app\nPORT=80\nCERT=\"line one\nline two\"\nTOKEN='pa$word'\nBLANK=\n";
    fs::write(&file, text).unwrap();
    let selected: HashSet<String> = ["BLANK", "CERT", "TOKEN"].map(String::from).into();

    for (name, value) in dotenv::read(text).unwrap().values {
        if selected.contains(&name) {
            vault.set("p", "dev", &name, &value.into()).unwrap();
        }
    }

    dotenv::replace(&file, &dotenv::remove(text, &selected).unwrap()).unwrap();

    let secrets = vault.secrets("p", "dev", None).unwrap();

    assert_eq!(
        exposed(&secrets),
        [
            ("BLANK", ""),
            ("CERT", "line one\nline two"),
            ("TOKEN", "pa$word")
        ]
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "# app\nPORT=80\n");
}

#[test]
fn exports_a_locked_environment_to_a_server() {
    let data = TempDir::new().unwrap();
    let vault = vault_with_project(data.path());
    let passphrase: SecretString = "correct horse".into();
    let protection = Protection::Locked(passphrase.clone());
    vault.add_environment("p", "prod", protection).unwrap();
    vault.set("p", "prod", "TOKEN", &"live".into()).unwrap();
    let (server_key, public_key) = generate_key();

    let secrets = vault.secrets("p", "prod", Some(&passphrase)).unwrap();
    let sealed = bundle::seal(&secrets, &public_key).unwrap();
    let received = bundle::open(&sealed, &server_key).unwrap();

    assert_eq!(exposed(&received), [("TOKEN", "live")]);
}
