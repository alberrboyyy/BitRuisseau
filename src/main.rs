mod config;

use crossterm::event::{Event, KeyCode};
use ratatui::layout::{Constraint, Flex, Layout};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, List, ListState, Paragraph};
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
                    // Entrée exécute le choix sélectionné, son index dans ITEMS
                    KeyCode::Enter => match state.selected() {
                        // TODO : Ajouter un dossier
                        Some(1) => break Ok(()),
                        _ => {}
                    },
                    _ => continue,
                }
            }
            _ => continue,
        }
    }
}

fn render(frame: &mut Frame, state: &mut ListState) {
    // Zone de la boîte : moitié de la largeur, tiers de la hauteur, au centre de l'écran
    let area = frame
        .area()
        .centered(Constraint::Ratio(1, 2), Constraint::Ratio(1, 3));

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" BitRuisseau ");

    // Zone intérieure de la boîte, sans les bordures
    let inner = block.inner(area);

    // Deux zones de 2 lignes, séparées par 1 ligne vide, groupées au milieu de la boîte
    let [message_area, list_area] =
        Layout::vertical([Constraint::Length(2), Constraint::Length(2)])
            .flex(Flex::Center)
            .spacing(1)
            .areas(inner);

    // Une List ne sait pas se centrer : on rétrécit sa zone à la largeur
    // du plus long choix, "► Ajouter un dossier" = 20 caractères, puis on la centre
    let list_area = list_area.centered_horizontally(Constraint::Length(20));

    let message = Paragraph::new(vec![
        Line::from("Bienvenue"),
        Line::from("Aucun dossier de musique configuré.").style(Style::new().fg(Color::DarkGray)),
    ])
    .centered();

    let list = List::new(ITEMS)
        .highlight_style(Style::new().bg(Color::DarkGray))
        .highlight_symbol("► ");

    frame.render_widget(block, area);
    frame.render_widget(message, message_area);
    frame.render_stateful_widget(list, list_area, state);
}
