use std::collections::HashSet;

use anyhow::{Result, ensure};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::is_interrupt;
use crate::vault::{Vault, validate_name};

pub enum Mode {
    List,
    NewName(String),
    Value { name: String, input: String },
    ConfirmDelete(String),
}

/// The state of the key manager.
pub struct App<'a> {
    vault: &'a Vault,
    project: &'a str,
    pub environments: Vec<String>,
    pub environment: usize,
    pub names: Vec<String>,
    pub empty: HashSet<String>,
    pub selected: usize,
    pub mode: Mode,
    pub message: String,
    pub done: bool,
}

impl<'a> App<'a> {
    pub fn new(vault: &'a Vault, project: &'a str, environment: &str) -> Result<Self> {
        let environments = vault.environments(project)?;
        ensure!(!environments.is_empty(), "no environment. Run `rhs init`");
        let current = environments.iter().position(|name| name == environment);

        let mut app = Self {
            vault,
            project,
            environment: current.unwrap_or(0),
            environments,
            names: Vec::new(),
            empty: HashSet::new(),
            selected: 0,
            mode: Mode::List,
            message: String::new(),
            done: false,
        };

        app.reload()?;

        Ok(app)
    }

    pub fn press(&mut self, key: KeyEvent) -> Result<()> {
        if is_interrupt(key) {
            self.done = true;

            return Ok(());
        }

        let control = key.modifiers.contains(KeyModifiers::CONTROL);

        if control && !key.modifiers.contains(KeyModifiers::ALT) {
            return Ok(());
        }

        self.message.clear();

        match std::mem::replace(&mut self.mode, Mode::List) {
            Mode::List => self.press_list(key.code)?,
            Mode::NewName(mut name) => match key.code {
                KeyCode::Esc => {}
                KeyCode::Enter => match validate_name(&name) {
                    Ok(()) => {
                        self.mode = Mode::Value {
                            name,
                            input: String::new(),
                        }
                    }
                    Err(error) => {
                        self.message = error.to_string();
                        self.mode = Mode::NewName(name);
                    }
                },
                code => {
                    edit(&mut name, code);
                    self.mode = Mode::NewName(name);
                }
            },
            Mode::Value { name, mut input } => match key.code {
                KeyCode::Esc => {}
                KeyCode::Enter => self.store(&name, input)?,
                code => {
                    edit(&mut input, code);
                    self.mode = Mode::Value { name, input };
                }
            },
            Mode::ConfirmDelete(name) => {
                if key.code == KeyCode::Char('y') {
                    self.vault
                        .unset(self.project, self.environment_name(), &name)?;
                    self.message = format!("Deleted {name}");
                    self.reload()?;
                }
            }
        }

        Ok(())
    }

    pub fn is_typing(&self) -> bool {
        matches!(self.mode, Mode::NewName(_) | Mode::Value { .. })
    }

    pub fn reject_paste(&mut self) {
        self.mode = Mode::List;
        self.message = "Several lines were pasted. Nothing saved; use `rhs import`".into();
    }

    pub fn environment_name(&self) -> &str {
        &self.environments[self.environment]
    }

    fn press_list(&mut self, code: KeyCode) -> Result<()> {
        let selected = self.names.get(self.selected).cloned();

        match code {
            KeyCode::Char('q') | KeyCode::Esc => self.done = true,
            KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected = (self.selected + 1).min(self.names.len().saturating_sub(1))
            }
            KeyCode::Tab => {
                self.environment = (self.environment + 1) % self.environments.len();
                self.selected = 0;
                self.reload()?;
            }
            KeyCode::Char('n') => self.mode = Mode::NewName(String::new()),
            KeyCode::Char('e') => {
                if let Some(name) = selected {
                    self.mode = Mode::Value {
                        name,
                        input: String::new(),
                    };
                }
            }
            KeyCode::Char('d') => {
                if let Some(name) = selected {
                    self.mode = Mode::ConfirmDelete(name);
                }
            }
            _ => {}
        }

        Ok(())
    }

    fn store(&mut self, name: &str, value: String) -> Result<()> {
        self.vault
            .set(self.project, self.environment_name(), name, &value.into())?;
        self.message = format!("Stored {name}");

        self.reload()
    }

    fn reload(&mut self) -> Result<()> {
        self.names = self.vault.names(self.project, self.environment_name())?;
        self.empty = self
            .vault
            .empty_names(self.project, self.environment_name())?;
        self.selected = self.selected.min(self.names.len().saturating_sub(1));

        Ok(())
    }
}

fn edit(text: &mut String, code: KeyCode) {
    match code {
        KeyCode::Char(c) => text.push(c),
        KeyCode::Backspace => {
            text.pop();
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use age::secrecy::ExposeSecret;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::App;
    use crate::vault::tests::vault;

    fn press(app: &mut App, keys: &[KeyCode]) {
        for &code in keys {
            app.press(KeyEvent::from(code)).unwrap();
        }
    }

    fn typed(text: &str) -> Vec<KeyCode> {
        let mut keys: Vec<KeyCode> = text.chars().map(KeyCode::Char).collect();
        keys.push(KeyCode::Enter);

        keys
    }

    #[test]
    fn ignores_control_shortcuts_in_a_value() {
        let (_folder, vault) = vault();
        let mut app = App::new(&vault, "p", "dev").unwrap();
        press(&mut app, &[KeyCode::Char('n')]);
        press(&mut app, &typed("TOKEN"));

        let shortcut = KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL);
        app.press(shortcut).unwrap();
        press(&mut app, &typed("abc"));

        let secrets = vault.secrets("p", "dev", None).unwrap();
        assert_eq!(secrets[0].1.expose_secret(), "abc");
    }

    #[test]
    fn adds_updates_and_deletes_a_key() {
        let (_folder, vault) = vault();
        let mut app = App::new(&vault, "p", "dev").unwrap();

        let value = || {
            let secrets = vault.secrets("p", "dev", None).unwrap();

            secrets[0].1.expose_secret().to_string()
        };

        press(&mut app, &[KeyCode::Char('n')]);
        press(&mut app, &typed("TOKEN"));
        press(&mut app, &typed("first"));
        assert_eq!(value(), "first");

        press(&mut app, &[KeyCode::Char('e')]);
        press(&mut app, &typed("second"));
        assert_eq!(value(), "second");

        press(&mut app, &[KeyCode::Char('d'), KeyCode::Char('n')]);
        assert_eq!(app.names, ["TOKEN"]);

        press(&mut app, &[KeyCode::Char('d'), KeyCode::Char('y')]);
        assert!(app.names.is_empty());
    }
}
