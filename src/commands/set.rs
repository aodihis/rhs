use age::secrecy::ExposeSecret;
use anyhow::{Result, bail};

use super::current;
use crate::prompt;
use crate::vault::validate_name;

pub fn run(environment: &str, name: &str) -> Result<()> {
    validate_name(name)?;
    let (vault, project) = current()?;
    vault.require_environment(&project.id, environment)?;
    let value = prompt::hidden(&format!("Value for {name} (hidden): "))?;

    let replaces_a_value = value.expose_secret().is_empty()
        && vault
            .names(&project.id, environment)?
            .iter()
            .any(|found| found == name)
        && !vault.empty_names(&project.id, environment)?.contains(name);

    if replaces_a_value && !prompt::confirm(&format!("Replace {name} with an empty value?"))? {
        bail!("{name} was not changed");
    }

    vault.set(&project.id, environment, name, &value)?;
    println!("Stored {name} in {environment}.");

    Ok(())
}
