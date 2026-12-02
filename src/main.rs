use crossterm::event::{Event, KeyCode};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::*;
use ratatui::{DefaultTerminal, Frame};

const ITEMS: [&str; 2] = ["Ajouter un dossier", "Quitter"];

struct App {
    state: ListState,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut state = ListState::default().with_selected(Some(1));
    loop {
        terminal.draw(|frame| render(frame, &mut state))?;
        let key = crossterm::event::read()?; // Read attend un event et le lit
        match key {
            // Compare si key est un KeyEvent
            Event::Key(k) => {
                // Compare si le code de k correspond a une de ces entrées
                match k.code {
                    KeyCode::Char('q') => {
                        break Ok(());
                    }
                    KeyCode::Up => {
                        state.select_previous();
                    }
                    KeyCode::Down => {
                        state.select_next();
                    }
                    _ => continue, // Sinon continue
                }
            }
            _ => continue,
        }
    }
}

fn render(frame: &mut Frame, state: &mut ListState) {
    let list = List::new(ITEMS)
        .highlight_style(Style::new())
        .highlight_symbol("► ");

    let area = frame
        .area()
        .centered(Constraint::Ratio(1, 2), Constraint::Ratio(1, 3));

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(frame.area());

    let block = ratatui::widgets::Block::bordered().title("Bienvenue");

    frame.render_stateful_widget(list, frame.area(), state);
    frame.render_widget(block, area);

    let outer_block = Block::bordered().title("Outer");
    let inner_block = Block::bordered().title("Inner");

    let outer_area = frame.area();
    let inner_area = outer_block.inner(outer_area);

    frame.render_widget(outer_block, outer_area);
    frame.render_widget(inner_block, inner_area);
}
