use anyhow::{Result, bail};

use super::current;

pub fn run(environment: &str, name: &str) -> Result<()> {
    let (vault, project) = current()?;

    if !vault.unset(&project.id, environment, name)? {
        bail!("{name:?} is not stored in {environment:?}");
    }

    println!("Removed {name} from {environment}.");

    Ok(())
}
