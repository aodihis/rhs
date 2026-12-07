use anyhow::Result;

use super::current;
use crate::prompt;
use crate::vault::validate_name;

pub fn run(environment: &str, name: &str) -> Result<()> {
    validate_name(name)?;
    let (vault, project) = current()?;
    vault.require_environment(&project.id, environment)?;
    let value = prompt::hidden(&format!("Value for {name} (hidden): "))?;
    vault.set(&project.id, environment, name, &value)?;
    println!("Stored {name} in {environment}.");

    Ok(())
}
