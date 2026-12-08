pub mod env;
pub mod exec;
pub mod export;
pub mod import;
pub mod init;
pub mod keygen;
pub mod manage;
pub mod set;
pub mod unset;

use anyhow::{Context, Result};

use crate::project::Project;
use crate::prompt;
use crate::vault::{Secrets, Vault};

/// Opens the vault for the project of the current folder.
pub fn current() -> Result<(Vault, Project)> {
    let project =
        Project::find(&std::env::current_dir()?)?.context("no `.rhs` file here. Copy it from another folder of this project, or run `rhs init` to start one")?;

    let vault = Vault::open_default()?;
    project.trust(&vault, prompt::confirm)?;

    Ok((vault, project))
}

/// Decrypts an environment, showing what the passphrase is for.
fn unlock(vault: &Vault, project: &Project, environment: &str, action: &str) -> Result<Secrets> {
    let passphrase = if vault.is_locked(&project.id, environment)? {
        let name = vault.project_name(&project.id)?.unwrap_or_default();
        eprintln!("Unlock {name:?} / {environment} to {action}");

        Some(prompt::hidden("Passphrase: ")?)
    } else {
        None
    };

    vault.secrets(&project.id, environment, passphrase.as_ref())
}
