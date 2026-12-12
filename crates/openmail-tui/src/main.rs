//! Interface terminal d'OpenMail.
//! ↑/↓ ou j/k : naviguer · c : nouveau message · r : répondre · q : quitter.

mod compose;
mod config;
mod theme;

use compose::{Composer, Outcome};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use openmail_core::{Draft, MailBackend, MailSender, MemoryBackend, Message};
use openmail_plugin::{KeywordTagger, PluginRegistry};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph, Wrap},
    DefaultTerminal, Frame,
};

/// Envoi factice du mode démo : ne sort rien sur le réseau.
struct DemoSender;

impl MailSender for DemoSender {
    fn send(&self, _draft: &Draft) -> openmail_core::Result<()> {
        Ok(())
    }
}

struct App {
    backend: Box<dyn MailBackend>,
    sender: Box<dyn MailSender>,
    composer: Option<Composer>,
    /// Dernier message d'état (texte, succès ?).
    status: Option<(String, bool)>,
    plugins: PluginRegistry,
    messages: Vec<(Message, Vec<String>)>,
    state: ListState,
}

impl App {
    fn new(backend: Box<dyn MailBackend>, sender: Box<dyn MailSender>) -> Self {
        let mut plugins = PluginRegistry::new();
        plugins.register(Box::new(KeywordTagger {
            keyword: "module".into(),
            tag: "idée".into(),
        }));
        let mut app = Self {
            backend,
            sender,
            composer: None,
            status: None,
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

    fn selected(&self) -> Option<&Message> {
        self.state
            .selected()
            .and_then(|i| self.messages.get(i))
            .map(|(m, _)| m)
    }

    /// Traite une touche ; renvoie `false` pour quitter.
    fn on_key(&mut self, key: crossterm::event::KeyEvent) -> bool {
        if let Some(c) = self.composer.as_mut() {
            match c.handle_key(key) {
                Outcome::Continue => {}
                Outcome::Cancel => {
                    self.composer = None;
                    self.status = Some(("Brouillon abandonné.".into(), true));
                }
                Outcome::Invalid(e) => self.status = Some((e, false)),
                Outcome::Send(d) => match self.sender.send(&d) {
                    Ok(()) => {
                        self.composer = None;
                        self.status =
                            Some((format!("Message envoyé à {}.", d.to.join(", ")), true));
                    }
                    Err(e) => self.status = Some((format!("Échec de l'envoi : {e}"), false)),
                },
            }
            return true;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return false,
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Char('c') => {
                self.composer = Some(Composer::new());
                self.status = None;
            }
            KeyCode::Char('r') => {
                if let Some(m) = self.selected() {
                    self.composer = Some(Composer::reply_to(m));
                    self.status = None;
                }
            }
            _ => {}
        }
        true
    }

    fn draw(&mut self, f: &mut Frame) {
        let [main_area, status_area] =
            Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(f.area());
        let [list_area, view_area] =
            Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
                .areas(main_area);

        f.render_widget(Block::default().style(theme::base()), f.area());
        let panel = |title: String, active: bool| {
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(if active {
                    theme::border_active()
                } else {
                    theme::border_inactive()
                })
                .title(Span::styled(title, theme::title()))
                .padding(ratatui::widgets::Padding::horizontal(1))
        };

        let items: Vec<ListItem> = self
            .messages
            .iter()
            .map(|(m, tags)| {
                let (marker, text_style) = if m.read {
                    (Span::raw("  "), theme::read())
                } else {
                    (Span::styled("● ", theme::unread_marker()), theme::unread())
                };
                let mut spans = vec![
                    marker,
                    Span::styled(format!("{} — {}", m.from, m.subject), text_style),
                ];
                spans.extend(
                    tags.iter()
                        .map(|t| Span::styled(format!(" [{t}]"), theme::tag())),
                );
                ListItem::new(Line::from(spans))
            })
            .collect();
        let title = format!(
            " ✉ OpenMail · {} · modules : {} ",
            self.backend.name(),
            self.plugins.names().join(", ")
        );
        let list = List::new(items)
            .block(panel(title, true))
            .highlight_style(theme::selected());
        f.render_stateful_widget(list, list_area, &mut self.state);

        let body: Vec<Line> = self
            .state
            .selected()
            .and_then(|i| self.messages.get(i))
            .map(|(m, _)| {
                let meta = |k: &str, v: String| {
                    Line::from(vec![
                        Span::styled(format!("{k} "), theme::read()),
                        Span::raw(v),
                    ])
                };
                let mut lines = vec![
                    meta("De :", m.from.clone()),
                    meta("À :", m.to.join(", ")),
                    Line::from(Span::styled(m.subject.clone(), theme::title())),
                    Line::raw(""),
                ];
                lines.extend(m.body.lines().map(|l| Line::raw(l.to_string())));
                lines
            })
            .unwrap_or_default();
        f.render_widget(
            Paragraph::new(body)
                .wrap(Wrap { trim: false })
                .block(panel(" Message ".into(), false)),
            view_area,
        );

        let status = match &self.status {
            Some((t, true)) => Span::styled(format!(" ✓ {t}"), theme::success()),
            Some((t, false)) => Span::styled(format!(" ⚠ {t}"), theme::error()),
            None => Span::styled(
                " c : nouveau message · r : répondre · ↑/↓ : naviguer · q : quitter",
                theme::read(),
            ),
        };
        f.render_widget(
            Paragraph::new(Line::from(status)).style(theme::base()),
            status_area,
        );

        if let Some(c) = &self.composer {
            c.draw(f, centered(main_area, 80, 85));
        }
    }
}

/// Choisit le backend : IMAP si un fichier de configuration existe, sinon démo.
/// Sans fichier de configuration, mode démo (aucun envoi réel).
fn pick_backend() -> Result<Accounts, String> {
    let Some(cfg) = config::load()? else {
        return Ok((Box::new(MemoryBackend::demo()), Box::new(DemoSender)));
    };
    let imap = cfg.server(&cfg.imap)?;
    let backend = openmail_net::ImapBackend::connect(&imap).map_err(|e| e.to_string())?;
    let smtp = cfg
        .smtp
        .as_ref()
        .ok_or("section [smtp] manquante dans la configuration")?;
    let sender =
        openmail_net::SmtpSender::new(&cfg.server(smtp)?, &cfg.email).map_err(|e| e.to_string())?;
    Ok((Box::new(backend), Box::new(sender)))
}

/// Zone centrée occupant `pw`% × `ph`% de `area`.
fn centered(area: Rect, pw: u16, ph: u16) -> Rect {
    let [_, v, _] = Layout::vertical([
        Constraint::Percentage((100 - ph) / 2),
        Constraint::Percentage(ph),
        Constraint::Percentage((100 - ph) / 2),
    ])
    .areas(area);
    let [_, h, _] = Layout::horizontal([
        Constraint::Percentage((100 - pw) / 2),
        Constraint::Percentage(pw),
        Constraint::Percentage((100 - pw) / 2),
    ])
    .areas(v);
    h
}

type Accounts = (Box<dyn MailBackend>, Box<dyn MailSender>);

fn run(mut terminal: DefaultTerminal, (backend, sender): Accounts) -> std::io::Result<()> {
    let mut app = App::new(backend, sender);
    app.move_by(0);
    loop {
        terminal.draw(|f| app.draw(f))?;
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press && !app.on_key(key) {
                return Ok(());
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

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn renders_demo_inbox() {
        let mut app = App::new(Box::new(MemoryBackend::demo()), Box::new(DemoSender));
        app.move_by(0);
        let (w, h) = (180, 9);
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let cells = term.backend().buffer().content();
        let rows: Vec<String> = cells
            .chunks(w as usize)
            .map(|r| r.iter().map(|c| c.symbol()).collect())
            .collect();
        let screen = rows.join("\n");
        println!("{screen}");
        assert!(screen.contains("OpenMail"));
        assert!(screen.contains("[idée]"));
    }

    #[test]
    fn compose_and_send_in_demo() {
        use crossterm::event::{KeyEvent, KeyModifiers};
        let mut app = App::new(Box::new(MemoryBackend::demo()), Box::new(DemoSender));
        let k = |c| KeyEvent::new(c, KeyModifiers::NONE);
        app.on_key(k(KeyCode::Char('c')));
        assert!(app.composer.is_some());
        for ch in "ami@example.org".chars() {
            app.on_key(k(KeyCode::Char(ch)));
        }
        // 'q' tapé dans le formulaire ne doit pas quitter l'appli
        assert!(app.on_key(k(KeyCode::Char('q'))));
        app.on_key(k(KeyCode::Backspace));
        let mut term = Terminal::new(TestBackend::new(120, 24)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let rows: Vec<String> = term
            .backend()
            .buffer()
            .content()
            .chunks(120)
            .map(|r| r.iter().map(|c| c.symbol()).collect())
            .collect();
        println!("{}", rows.join("\n"));
        app.on_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
        assert!(app.composer.is_none());
        assert!(matches!(&app.status, Some((t, true)) if t.contains("ami@example.org")));
    }
}
