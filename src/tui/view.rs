use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, List, ListState, Paragraph};

use super::app::{App, Mode};

const MASK: &str = "••••••••";

pub fn draw(frame: &mut Frame, app: &App) {
    let [list_area, input_area, help_area] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let width = app.names.iter().map(String::len).max().unwrap_or(0);

    let rows: Vec<String> = app
        .names
        .iter()
        .map(|name| {
            let mask = if app.empty.contains(name) { "" } else { MASK };

            format!("{name:width$}  {mask}")
        })
        .collect();

    let title = format!(" rhs: {} ", app.environment_name());

    let list = List::new(rows)
        .block(Block::bordered().title(title))
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED));

    let mut state = ListState::default().with_selected(Some(app.selected));
    frame.render_stateful_widget(list, list_area, &mut state);

    let (label, text) = match &app.mode {
        Mode::List => (" status ".into(), app.message.clone()),
        Mode::NewName(name) => (" new key name ".into(), format!("{name}  {}", app.message)),
        Mode::Value { name, input } => (
            format!(" value for {name} "),
            "•".repeat(input.chars().count()),
        ),
        Mode::ConfirmDelete(name) => (" confirm ".into(), format!("Delete {name}? y/N")),
    };

    frame.render_widget(
        Paragraph::new(text).block(Block::bordered().title(label)),
        input_area,
    );

    let help = match app.mode {
        Mode::List => "n new  e update  d delete  Tab environment  q quit",
        Mode::ConfirmDelete(_) => "y delete  any other key cancels",
        _ => "Enter save  Esc cancel",
    };

    frame.render_widget(Paragraph::new(help), help_area);
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyCode, KeyEvent};

    use super::draw;
    use crate::tui::app::App;
    use crate::vault::tests::vault;

    #[test]
    fn never_shows_a_value() {
        let (_folder, vault) = vault();
        vault.set("p", "dev", "TOKEN", &"stored".into()).unwrap();
        let mut app = App::new(&vault, "p", "dev").unwrap();
        let mut terminal = Terminal::new(TestBackend::new(60, 10)).unwrap();

        for code in [KeyCode::Char('e'), KeyCode::Char('Z'), KeyCode::Char('Q')] {
            app.press(KeyEvent::from(code)).unwrap();
        }

        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let screen = format!("{:?}", terminal.backend().buffer());

        assert!(screen.contains("TOKEN"));
        assert!(!screen.contains("stored"));
        assert!(!screen.contains("ZQ"));
    }

    #[test]
    fn masks_only_a_value_that_is_not_empty() {
        let (_folder, vault) = vault();
        vault.set("p", "dev", "BLANK", &"".into()).unwrap();
        vault.set("p", "dev", "TOKEN", &"stored".into()).unwrap();
        let app = App::new(&vault, "p", "dev").unwrap();
        let mut terminal = Terminal::new(TestBackend::new(60, 10)).unwrap();

        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let screen = format!("{:?}", terminal.backend().buffer());
        let row = |name| screen.lines().find(|line| line.contains(name)).unwrap();

        assert!(!row("BLANK").contains('•'));
        assert!(row("TOKEN").contains('•'));
    }
}
