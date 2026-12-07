mod app;
mod checklist;
mod view;

use anyhow::Result;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use app::App;
pub use checklist::select;

use crate::prompt;
use crate::vault::{DEFAULT_ENVIRONMENT, Vault};

/// Shows the key manager until the user quits.
pub fn manage(vault: &Vault, project: &str) -> Result<()> {
    let mut app = App::new(vault, project, DEFAULT_ENVIRONMENT)?;

    with_terminal(|terminal| {
        while !app.done {
            terminal.draw(|frame| view::draw(frame, &app))?;
            let key = next_key()?;

            if key.code == KeyCode::Enter && app.is_typing() && prompt::drain_input()? {
                app.reject_paste();
            } else {
                app.press(key)?;
            }
        }

        Ok(())
    })
}

fn with_terminal<T>(screen: impl FnOnce(&mut DefaultTerminal) -> Result<T>) -> Result<T> {
    prompt::require_terminal()?;
    let mut terminal = ratatui::try_init()?;
    let result = screen(&mut terminal);
    ratatui::restore();

    result
}

fn next_key() -> Result<KeyEvent> {
    loop {
        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            return Ok(key);
        }
    }
}

fn is_interrupt(key: KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c')
}
