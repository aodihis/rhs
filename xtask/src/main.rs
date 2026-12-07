mod comments;
mod syntax;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs, io};

/// A rule broken at a line of a source file.
struct Violation {
    line: usize,
    rule: &'static str,
    message: String,
}

/// Runs the format check, Clippy and the source rules, and fails if any of them fails.
fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let formatted = cargo(&root, &["fmt", "--all", "--check"]);

    let linted = cargo(
        &root,
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    );

    let checked = match check_sources(&root) {
        Ok(passed) => passed,
        Err(error) => {
            eprintln!("cannot read the sources: {error}");

            false
        }
    };

    if formatted && linted && checked {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cargo(root: &Path, args: &[&str]) -> bool {
    let program = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());

    Command::new(program)
        .args(args)
        .current_dir(root)
        .status()
        .is_ok_and(|status| status.success())
}

fn check_sources(root: &Path) -> io::Result<bool> {
    let mut files = Vec::new();
    collect_rust_files(root, &mut files)?;
    let mut passed = true;

    for file in files {
        let source = fs::read_to_string(&file)?;
        let mut violations = comments::check(&source);
        violations.extend(syntax::check(&source));
        violations.sort_by_key(|violation| violation.line);
        let name = file.strip_prefix(root).unwrap_or(&file).display();

        for Violation {
            line,
            rule,
            message,
        } in violations
        {
            eprintln!("{name}:{line}: [{rule}] {message}");
            passed = false;
        }
    }

    Ok(passed)
}

fn collect_rust_files(directory: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();

        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();

        if path.is_dir() {
            if name != "target" && !name.starts_with('.') {
                collect_rust_files(&path, files)?;
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }

    Ok(())
}
