use crossterm::event::{Event, KeyCode};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{DefaultTerminal, Frame};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        let key = crossterm::event::read()?; // Read attend un event et le lit
        match key {
            // Compare si key est un KeyEvent
            Event::Key(k) => {
                // Compare si le code de k est le meme que q
                if k.code == KeyCode::Char('q') {
                    break Ok(());
                }
            }
            _ => continue,
        }
    }
}

fn render(frame: &mut Frame) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(frame.area());

    frame.render_widget("hello world", frame.area());
}
