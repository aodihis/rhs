use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

use age::secrecy::{ExposeSecret, SecretString};
use anyhow::{Context, Result};

use super::{current, unlock};
use crate::vault::{Secrets, bundle};

pub fn from_vault(environment: &str, command: &[OsString]) -> Result<i32> {
    let child = prepare(command)?;
    let (vault, project) = current()?;
    let action = format!("run {command:?}");
    let secrets = unlock(&vault, &project, environment, &action)?;

    run(child, &secrets)
}

/// Runs with secrets from an exported bundle, without a vault or project.
pub fn from_bundle(bundle_file: &Path, key_file: &Path, command: &[OsString]) -> Result<i32> {
    let key: SecretString = fs::read_to_string(key_file)
        .with_context(|| format!("cannot read {}", key_file.display()))?
        .into();

    let sealed =
        fs::read(bundle_file).with_context(|| format!("cannot read {}", bundle_file.display()))?;

    run(prepare(command)?, &bundle::open(&sealed, &key)?)
}

/// Finds the program before any secret is unlocked.
fn prepare(command: &[OsString]) -> Result<Command> {
    let (program, arguments) = command.split_first().context("no command given")?;

    let path = which::which(program)
        .with_context(|| format!("cannot find {}", program.to_string_lossy()))?;

    let mut child = Command::new(path);
    child.args(arguments);

    Ok(child)
}

fn run(mut child: Command, secrets: &Secrets) -> Result<i32> {
    for (name, value) in secrets {
        child.env(name, value.expose_secret());
    }

    start(child)
}

/// Replaces this process, so signals reach the program directly.
#[cfg(unix)]
fn start(mut child: Command) -> Result<i32> {
    use std::os::unix::process::CommandExt;

    Err(child.exec()).context("cannot start the command")
}

#[cfg(not(unix))]
fn start(mut child: Command) -> Result<i32> {
    #[cfg(windows)]
    ctrlc::set_handler(|| {})?;

    let status = child.status().context("cannot start the command")?;

    Ok(status.code().unwrap_or(1))
}
