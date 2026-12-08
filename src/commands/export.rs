use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::{current, unlock};
use crate::vault::{bundle, check_public_key};

pub fn run(environment: &str, public_key_file: &Path, output: &Path) -> Result<()> {
    let public_key = fs::read_to_string(public_key_file)
        .with_context(|| format!("cannot read {}", public_key_file.display()))?;

    check_public_key(public_key.trim())?;
    let (vault, project) = current()?;
    let action = format!("export it to {:?}", public_key_file.display());
    let secrets = unlock(&vault, &project, environment, &action)?;
    fs::write(output, bundle::seal(&secrets, public_key.trim())?)?;
    println!("Wrote {} keys to {}.", secrets.len(), output.display());

    Ok(())
}
