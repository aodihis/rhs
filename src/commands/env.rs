use anyhow::Result;

use super::current;
use crate::prompt;
use crate::vault::Protection;

pub fn add(name: &str, open: bool) -> Result<()> {
    let (vault, project) = current()?;
    vault.check_new_environment(&project.id, name)?;

    let protection = if open {
        Protection::Open
    } else {
        println!("A forgotten passphrase cannot be recovered.");

        Protection::Locked(prompt::new_passphrase()?)
    };

    vault.add_environment(&project.id, name, protection)?;
    println!("Added {name}.");

    Ok(())
}
