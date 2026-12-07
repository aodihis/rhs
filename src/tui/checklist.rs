use anyhow::Result;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::KeyCode;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, List, ListState};

use super::{is_interrupt, next_key, with_terminal};

/// Lets the user pick names. Escape picks nothing.
pub fn select(names: Vec<String>) -> Result<Vec<String>> {
    with_terminal(|terminal| pick(terminal, names))
}

fn pick(terminal: &mut DefaultTerminal, names: Vec<String>) -> Result<Vec<String>> {
    let mut picked = vec![false; names.len()];
    let mut state = ListState::default().with_selected(Some(0));

    loop {
        let rows: Vec<String> = names
            .iter()
            .zip(&picked)
            .map(|(name, picked)| format!("[{}] {name}", if *picked { 'x' } else { ' ' }))
            .collect();

        let list = List::new(rows)
            .block(Block::bordered().title(" Space pick  a all  Enter import  Esc cancel "))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED));

        terminal.draw(|frame| frame.render_stateful_widget(list, frame.area(), &mut state))?;

        let key = next_key()?;

        if is_interrupt(key) {
            return Ok(Vec::new());
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => state.select_previous(),
            KeyCode::Down | KeyCode::Char('j') => state.select_next(),
            KeyCode::Char(' ') => {
                if let Some(row) = state.selected().and_then(|index| picked.get_mut(index)) {
                    *row = !*row;
                }
            }
            KeyCode::Char('a') => {
                let all = picked.iter().all(|row| *row);
                picked.fill(!all);
            }
            KeyCode::Enter => break,
            KeyCode::Esc | KeyCode::Char('q') => return Ok(Vec::new()),
            _ => {}
        }
    }

    Ok(names
        .into_iter()
        .zip(picked)
        .filter_map(|(name, picked)| picked.then_some(name))
        .collect())
}
