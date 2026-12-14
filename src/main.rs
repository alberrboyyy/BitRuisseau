mod config;
mod library;

use config::Config;
use std::path::PathBuf;

use crossterm::event::{Event, KeyCode};
use ratatui::layout::{Constraint, Flex, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, List, ListState, Paragraph};
use ratatui::{DefaultTerminal, Frame};

const ITEMS: [&str; 2] = ["Ajouter un dossier", "Quitter"];

/// Écran actuellement affiché
enum Screen {
    Welcome,
    Library,
    AddFolder,
}

/// État de l'application, conservé d'un tour de boucle à l'autre
struct App {
    screen: Screen,
    welcome_state: ListState,
    path_input: String,
    /// Vrai si le dernier chemin validé n'existe pas
    path_error: bool,
    tracks: Vec<PathBuf>,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(run_app)?;
    Ok(())
}

fn run_app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut config = Config::load();

    // Sans dossier configuré, c'est un premier démarrage : écran de bienvenue
    let mut app = App {
        screen: if config.folders.is_empty() {
            Screen::Welcome
        } else {
            Screen::Library
        },
        welcome_state: ListState::default().with_selected(Some(1)),
        path_input: String::new(),
        path_error: false,
        tracks: library::scan(&config.folders),
    };

    loop {
        terminal.draw(|frame| render(frame, &mut app))?;
        let key = crossterm::event::read()?; // Read attend un event et le lit
        match key {
            // Compare si key est un KeyEvent
            Event::Key(k) => {
                // Les touches dépendent de l'écran affiché
                match app.screen {
                    Screen::Welcome => match k.code {
                        KeyCode::Char('q') => break Ok(()),
                        KeyCode::Up => app.welcome_state.select_previous(),
                        KeyCode::Down => app.welcome_state.select_next(),
                        // Entrée exécute le choix sélectionné, son index dans ITEMS
                        KeyCode::Enter => match app.welcome_state.selected() {
                            Some(0) => app.screen = Screen::AddFolder,
                            Some(1) => break Ok(()),
                            _ => {}
                        },
                        _ => {}
                    },
                    Screen::Library => match k.code {
                        KeyCode::Char('q') => break Ok(()),
                        _ => {}
                    },
                    Screen::AddFolder => match k.code {
                        // Système de stack pour assigner la variable
                        KeyCode::Char(c) => {
                            app.path_input.push(c);
                            app.path_error = false;
                        }
                        KeyCode::Backspace => {
                            app.path_input.pop();
                            app.path_error = false;
                        }
                        // Entrée valide le chemin saisi
                        KeyCode::Enter => {
                            let path = PathBuf::from(app.path_input.trim());
                            if path.is_dir() {
                                // Pas de doublon si le dossier est déjà configuré
                                if !config.folders.contains(&path) {
                                    config.folders.push(path);
                                    config.save()?;
                                    // On actualise la liste des morceaux
                                    app.tracks = library::scan(&config.folders);
                                }
                                app.path_input.clear();
                                app.screen = Screen::Library;
                            } else {
                                app.path_error = true;
                            }
                        }
                        // Échap vide le champ et revient à l'écran de bienvenue
                        KeyCode::Esc => {
                            app.path_input.clear();
                            app.path_error = false;
                            app.screen = Screen::Welcome;
                        }
                        _ => {}
                    },
                }
            }
            _ => continue,
        }
    }
}

/// Dessine l'écran correspondant à app.screen
fn render(frame: &mut Frame, app: &mut App) {
    match app.screen {
        Screen::Welcome => render_welcome(frame, &mut app.welcome_state),
        Screen::Library => render_library(frame, &app.tracks),
        Screen::AddFolder => render_add_folder(frame, &app.path_input, app.path_error),
    }
}

fn render_welcome(frame: &mut Frame, state: &mut ListState) {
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

fn render_library(frame: &mut Frame, tracks: &[PathBuf]) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Médiathèque ")
        .title_top(Line::from(format!(" {} morceaux ", tracks.len())).right_aligned());
    let inner = block.inner(frame.area());

    frame.render_widget(block, frame.area());

    if tracks.is_empty() {
        let message = Paragraph::new("Aucun morceau trouvé.")
            .style(Style::new().fg(Color::DarkGray))
            .centered();
        frame.render_widget(message, inner);
        return;
    }

    let names: Vec<String> = tracks
        .iter()
        .map(|path| {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        })
        .collect();
    frame.render_widget(List::new(names), inner);
}

fn render_add_folder(frame: &mut Frame, path: &str, error: bool) {
    // Boite au centre comme dans welcome_screen
    let area = frame
        .area()
        .centered(Constraint::Ratio(1, 2), Constraint::Ratio(1, 2));

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Ajouter un dossier ");
    let inner = block.inner(area);

    let [content_area, keys_area] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);

    // Une ligne de titre, trois lignes pour la case avec ses bordures
    // Une ligne de plus en dessous pour le message d'erreur
    let [path_label_area, input_area, error_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(content_area);

    let path_label = Paragraph::new(" Chemin").style(Style::new().add_modifier(Modifier::BOLD));
    let input = Paragraph::new(format!("{path}█")).block(Block::bordered());

    let key = Style::new().add_modifier(Modifier::BOLD);
    let label = Style::new().fg(Color::DarkGray);
    let keys = Line::from(vec![
        Span::styled(" Entrée", key),
        Span::styled(" Valider   ", label),
        Span::styled("Échap", key),
        Span::styled(" Annuler", label),
    ]);

    frame.render_widget(block, area);
    frame.render_widget(path_label, path_label_area);
    frame.render_widget(input, input_area);
    if error {
        let message = Paragraph::new(" Dossier introuvable").style(Style::new().fg(Color::Red));
        frame.render_widget(message, error_area);
    }
    frame.render_widget(keys, keys_area);
}
