use std::io::{self, IsTerminal, Write};
use std::time::Duration;

use age::secrecy::{ExposeSecret, SecretString};
use anyhow::{Result, bail};
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::crossterm::terminal;

const MIN_PASSPHRASE: usize = 8;

const PASTE_GAP: Duration = Duration::from_millis(50);

pub fn require_terminal() -> Result<()> {
    if !io::stdin().is_terminal() {
        bail!("this needs a person at a terminal");
    }

    Ok(())
}

/// Reads a line from the terminal without showing it.
pub fn hidden(label: &str) -> Result<SecretString> {
    require_terminal()?;

    let line: SecretString = rpassword::prompt_password(label)?.into();

    terminal::enable_raw_mode()?;
    let more = drain_input();
    terminal::disable_raw_mode()?;

    if more? {
        bail!("several lines were pasted. Use `rhs import` for multi-line values");
    }

    Ok(line)
}

/// Discards waiting input, so a pasted tail never reaches the shell or the screen.
pub fn drain_input() -> Result<bool> {
    let mut found = false;

    while event::poll(PASTE_GAP)? {
        if let Event::Key(key) = event::read()? {
            found |= key.kind == KeyEventKind::Press;
        }
    }

    Ok(found)
}

pub fn new_passphrase() -> Result<SecretString> {
    let passphrase = hidden("New passphrase: ")?;

    if passphrase.expose_secret().chars().count() < MIN_PASSPHRASE {
        bail!("use at least {MIN_PASSPHRASE} characters");
    }

    if hidden("Repeat passphrase: ")?.expose_secret() != passphrase.expose_secret() {
        bail!("the passphrases differ");
    }

    Ok(passphrase)
}

pub fn confirm(question: &str) -> Result<bool> {
    require_terminal()?;
    eprint!("{question} [y/N] ");
    io::stderr().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;

    Ok(matches!(answer.trim(), "y" | "Y" | "yes"))
}
