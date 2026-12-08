use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::current;
use crate::{dotenv, prompt, tui};

pub fn run(environment: &str, file: &Path) -> Result<()> {
    let (vault, project) = current()?;
    vault.require_environment(&project.id, environment)?;

    let text =
        fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))?;

    let import = dotenv::read(&text)?;

    if !import.skipped.is_empty() {
        let skipped: Vec<&str> = import.skipped.iter().map(String::as_str).collect();
        println!(
            "Left in the file (empty, unsupported name or uses `$`): {}. Add by hand with `rhs set`.",
            skipped.join(", ")
        );
    }

    if import.values.is_empty() {
        println!("Nothing imported.");

        return Ok(());
    }

    let names = import.values.keys().cloned().collect();
    let selected: HashSet<String> = tui::select(names)?.into_iter().collect();

    if selected.is_empty() {
        println!("Nothing imported.");

        return Ok(());
    }

    for (name, value) in import.values {
        if selected.contains(&name) {
            vault.set(&project.id, environment, &name, &value.into())?;
        }
    }

    println!("Imported {} keys into {environment}.", selected.len());

    if prompt::confirm(&format!("Remove them from {}?", file.display()))? {
        dotenv::replace(file, &dotenv::remove(&text, &selected)?)?;
        println!("Removed. Git history may still hold old values, so rotate any that were shared.");
    }

    Ok(())
}
