//! Interface terminal d'OpenMail (démo) : ↑/↓ ou j/k pour naviguer, q pour quitter.

mod config;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use openmail_core::{MailBackend, MemoryBackend, Message};
use openmail_plugin::{KeywordTagger, PluginRegistry};
use ratatui::{
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    DefaultTerminal, Frame,
};

struct App {
    backend: Box<dyn MailBackend>,
    plugins: PluginRegistry,
    messages: Vec<(Message, Vec<String>)>,
    state: ListState,
}

impl App {
    fn new(backend: Box<dyn MailBackend>) -> Self {
        let mut plugins = PluginRegistry::new();
        plugins.register(Box::new(KeywordTagger {
            keyword: "module".into(),
            tag: "idée".into(),
        }));
        let mut app = Self {
            backend,
            plugins,
            messages: Vec::new(),
            state: ListState::default(),
        };
        app.reload();
        app.state.select(Some(0));
        app
    }

    fn reload(&mut self) {
        let msgs = self.backend.messages("INBOX").unwrap_or_default();
        self.messages = msgs
            .into_iter()
            .filter_map(|m| self.plugins.process(&m).map(|tags| (m, tags)))
            .collect();
    }

    fn move_by(&mut self, delta: isize) {
        if self.messages.is_empty() {
            return;
        }
        let len = self.messages.len() as isize;
        let i = self.state.selected().unwrap_or(0) as isize;
        let next = (i + delta).rem_euclid(len) as usize;
        self.state.select(Some(next));
        let id = self.messages[next].0.id.clone();
        let _ = self.backend.mark_read("INBOX", &id);
        self.reload();
    }

    fn draw(&mut self, f: &mut Frame) {
        let [list_area, view_area] =
            Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
                .areas(f.area());

        let items: Vec<ListItem> = self
            .messages
            .iter()
            .map(|(m, tags)| {
                let mark = if m.read { "  " } else { "● " };
                let tags = tags.iter().map(|t| format!(" [{t}]")).collect::<String>();
                ListItem::new(format!("{mark}{} — {}{tags}", m.from, m.subject))
            })
            .collect();
        let title = format!(
            " Boîte de réception · {} · modules : {} ",
            self.backend.name(),
            self.plugins.names().join(", ")
        );
        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(title))
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        f.render_stateful_widget(list, list_area, &mut self.state);

        let body = self
            .state
            .selected()
            .and_then(|i| self.messages.get(i))
            .map(|(m, _)| {
                format!(
                    "De : {}\nÀ : {}\nObjet : {}\n\n{}",
                    m.from,
                    m.to.join(", "),
                    m.subject,
                    m.body
                )
            })
            .unwrap_or_default();
        f.render_widget(
            Paragraph::new(body).wrap(Wrap { trim: false }).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Message (q pour quitter) "),
            ),
            view_area,
        );
    }
}

/// Choisit le backend : IMAP si un fichier de configuration existe, sinon démo.
fn pick_backend() -> Result<Box<dyn MailBackend>, String> {
    match config::load()? {
        None => Ok(Box::new(MemoryBackend::demo())),
        Some(cfg) => {
            let server = cfg.server(&cfg.imap)?;
            let backend = openmail_net::ImapBackend::connect(&server).map_err(|e| e.to_string())?;
            Ok(Box::new(backend))
        }
    }
}

fn run(mut terminal: DefaultTerminal, backend: Box<dyn MailBackend>) -> std::io::Result<()> {
    let mut app = App::new(backend);
    app.move_by(0);
    loop {
        terminal.draw(|f| app.draw(f))?;
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Down | KeyCode::Char('j') => app.move_by(1),
                KeyCode::Up | KeyCode::Char('k') => app.move_by(-1),
                _ => {}
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    // Connexion avant d'ouvrir l'interface, pour afficher clairement une éventuelle erreur.
    let backend = match pick_backend() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("OpenMail : {e}");
            std::process::exit(1);
        }
    };
    let terminal = ratatui::init();
    let result = run(terminal, backend);
    ratatui::restore();
    result
}
