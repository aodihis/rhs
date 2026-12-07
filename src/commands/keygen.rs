use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use age::secrecy::ExposeSecret;
use anyhow::{Context, Result};

use crate::vault::generate_key;

/// Writes a new private key, never over an existing file, and prints its public key.
pub fn run(output: &Path) -> Result<()> {
    let (key, public_key) = generate_key();

    if let Some(folder) = output.parent() {
        fs::create_dir_all(folder)?;
    }

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);

    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o400);

    let mut file = options
        .open(output)
        .with_context(|| format!("cannot create {}", output.display()))?;

    writeln!(file, "{}", key.expose_secret())?;
    eprintln!("Private key written to {}. Public key:", output.display());
    println!("{public_key}");

    Ok(())
}
