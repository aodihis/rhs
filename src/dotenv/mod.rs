use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result, bail};
use tempfile::NamedTempFile;

use crate::vault::{validate_name, validate_value};

const BYTE_ORDER_MARK: char = '\u{feff}';

/// The entries of a file that can be stored exactly, and the names that cannot.
pub struct Import {
    pub values: BTreeMap<String, String>,
    pub skipped: BTreeSet<String>,
}

pub fn read(text: &str) -> Result<Import> {
    let mut values: BTreeMap<String, String> = parse(text)?.into_iter().collect();
    let mut skipped = BTreeSet::new();

    for entry in entries(text) {
        for (name, _) in parse(&entry)? {
            if expands(&entry) {
                skipped.insert(name);
            } else {
                skipped.remove(&name);
            }
        }
    }

    for (name, value) in &values {
        if validate_name(name).is_err() || validate_value(value).is_err() {
            skipped.insert(name.clone());
        }
    }

    values.retain(|name, _| !skipped.contains(name));

    Ok(Import { values, skipped })
}

fn parse(text: &str) -> Result<Vec<(String, String)>> {
    let text = text.trim_start_matches(BYTE_ORDER_MARK);

    dotenvy::from_read_iter(text.as_bytes())
        .collect::<dotenvy::Result<_>>()
        .map_err(|_| anyhow::anyhow!("cannot parse the file"))
}

/// Returns `text` without the named entries, failing if any other entry would change.
pub fn remove(text: &str, names: &HashSet<String>) -> Result<String> {
    let mut kept = String::new();

    for entry in entries(text) {
        if !parse(&entry)?.iter().any(|(name, _)| names.contains(name)) {
            kept.push_str(&entry);
        }
    }

    let mut expected = parse(text)?;
    expected.retain(|(name, _)| !names.contains(name));

    if parse(&kept)? != expected {
        bail!("cannot remove these keys safely. Edit the file by hand");
    }

    Ok(kept)
}

/// Replaces the file in one step, keeping its permissions and leaving no copy.
pub fn replace(path: &Path, text: &str) -> Result<()> {
    let path = fs::canonicalize(path)?;
    let folder = path.parent().context("the file has no folder")?;
    let mut file = NamedTempFile::new_in(folder)?;
    file.write_all(text.as_bytes())?;
    file.as_file()
        .set_permissions(fs::metadata(&path)?.permissions())?;
    file.persist(&path)?;

    Ok(())
}

/// Splits a file into lines, keeping a multi-line value in one piece.
fn entries(text: &str) -> Vec<String> {
    let mut lines = text.split_inclusive('\n');
    let mut entries = Vec::new();

    while let Some(line) = lines.next() {
        let mut entry = line.to_string();

        while parse(&entry).is_err() {
            let Some(next) = lines.next() else { break };
            entry.push_str(next);
        }

        entries.push(entry);
    }

    entries
}

/// Whether `$` in the entry would be read as a variable, changing the value.
fn expands(entry: &str) -> bool {
    let literal = entry
        .split_once('=')
        .and_then(|(_, value)| value.trim_start().strip_prefix('\''))
        .and_then(|value| value.split_once('\''))
        .is_some_and(|(_, rest)| rest.trim().is_empty() || rest.trim().starts_with('#'));

    entry.contains('$') && !literal
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{read, remove, replace};

    fn names(list: &[&str]) -> HashSet<String> {
        list.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn removes_only_the_selected_entries() {
        let text = "# keys\nA=1\nexport B=\"two\nC=inside\"\nC='3'\n\nD=4";

        let kept = remove(text, &names(&["B", "D"])).unwrap();

        assert_eq!(kept, "# keys\nA=1\nC='3'\n\n");
    }

    #[test]
    fn skips_values_it_cannot_store_exactly() {
        let text = "\u{feff}A=1\nB=pa$word\nC=\"x${A}\"\nD='$2b$10'\nE=\nf.g=1\n";

        let import = read(text).unwrap();

        assert_eq!(import.values.keys().collect::<Vec<_>>(), ["A", "D"]);
        assert_eq!(import.values["D"], "$2b$10");
        assert_eq!(
            import.skipped,
            ["B", "C", "E", "f.g"].map(String::from).into()
        );
    }

    #[test]
    fn refuses_a_removal_that_changes_another_value() {
        assert!(remove("A=1\nB=${A}\n", &names(&["A"])).is_err());
    }

    #[test]
    fn replaces_the_file_without_leaving_a_copy() {
        let folder = tempfile::TempDir::new().unwrap();
        let path = folder.path().join(".env");
        std::fs::write(&path, "A=1\n").unwrap();

        replace(&path, "B=2\n").unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "B=2\n");
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
    }
}
