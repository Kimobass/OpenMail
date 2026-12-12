//! Fenêtre de composition : écrire un mail (nouveau ou réponse) et l'envoyer.
//!
//! Tab / Maj+Tab : changer de champ · Ctrl+S : envoyer · Échap : annuler.

use crate::theme;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use openmail_core::{Draft, Message};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    To,
    Subject,
    Body,
}

/// Ce que l'appli doit faire après une touche.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Cancel,
    Send(Draft),
    Invalid(String),
}

#[derive(Debug, Default)]
pub struct Composer {
    pub to: String,
    pub subject: String,
    pub body: String,
    focus: Option<Field>,
}

impl Composer {
    pub fn new() -> Self {
        Self {
            focus: Some(Field::To),
            ..Default::default()
        }
    }

    /// Prépare une réponse : destinataire, « Re: » et message cité.
    pub fn reply_to(m: &Message) -> Self {
        let subject = if m.subject.to_lowercase().starts_with("re:") {
            m.subject.clone()
        } else {
            format!("Re: {}", m.subject)
        };
        let quoted: String = m.body.lines().map(|l| format!("> {l}\n")).collect();
        Self {
            to: m.from.clone(),
            subject,
            body: format!("\n\n{} a écrit :\n{quoted}", m.from),
            focus: Some(Field::Body),
        }
    }

    pub fn focus(&self) -> Field {
        self.focus.unwrap_or(Field::To)
    }

    fn field_mut(&mut self) -> &mut String {
        match self.focus() {
            Field::To => &mut self.to,
            Field::Subject => &mut self.subject,
            Field::Body => &mut self.body,
        }
    }

    fn cycle(&mut self, forward: bool) {
        use Field::*;
        self.focus = Some(match (self.focus(), forward) {
            (To, true) | (Body, false) => Subject,
            (Subject, true) | (To, false) => Body,
            (Body, true) | (Subject, false) => To,
        });
    }

    pub fn draft(&self) -> Result<Draft, String> {
        let to: Vec<String> = self
            .to
            .split([',', ';'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        if to.is_empty() {
            return Err("Ajoute au moins un destinataire.".into());
        }
        if let Some(bad) = to.iter().find(|a| !a.contains('@')) {
            return Err(format!("Adresse invalide : {bad}"));
        }
        Ok(Draft {
            to,
            subject: self.subject.clone(),
            body: self.body.clone(),
        })
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => return Outcome::Cancel,
            KeyCode::Char('s') if ctrl => {
                return match self.draft() {
                    Ok(d) => Outcome::Send(d),
                    Err(e) => Outcome::Invalid(e),
                }
            }
            KeyCode::Tab => self.cycle(true),
            KeyCode::BackTab => self.cycle(false),
            KeyCode::Enter if self.focus() == Field::Body => self.body.push('\n'),
            KeyCode::Enter => self.cycle(true),
            KeyCode::Backspace => {
                self.field_mut().pop();
            }
            KeyCode::Char(c) if !ctrl => self.field_mut().push(c),
            _ => {}
        }
        Outcome::Continue
    }

    pub fn draw(&self, f: &mut Frame, area: Rect) {
        f.render_widget(Clear, area);
        let outer = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(theme::border_active())
            .title(Span::styled(" ✉ Nouveau message ", theme::title()))
            .title_bottom(Span::styled(
                " Tab : champ suivant · Ctrl+S : envoyer · Échap : annuler ",
                theme::read(),
            ))
            .style(theme::base());
        let inner = outer.inner(area);
        f.render_widget(outer, area);

        let [to_a, subj_a, body_a] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(3),
        ])
        .areas(inner);
        let cursor = "▏";
        let field = |label: &'static str, value: &str, which: Field| {
            let active = self.focus() == which;
            let text = if active {
                format!("{value}{cursor}")
            } else {
                value.to_string()
            };
            Paragraph::new(text).wrap(Wrap { trim: false }).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(if active {
                        theme::border_active()
                    } else {
                        theme::border_inactive()
                    })
                    .title(Line::from(Span::styled(label, theme::read()))),
            )
        };
        f.render_widget(field(" À ", &self.to, Field::To), to_a);
        f.render_widget(field(" Objet ", &self.subject, Field::Subject), subj_a);
        f.render_widget(field(" Message ", &self.body, Field::Body), body_a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openmail_core::MessageId;

    fn key(c: KeyCode) -> KeyEvent {
        KeyEvent::new(c, KeyModifiers::NONE)
    }

    fn typ(c: &mut Composer, s: &str) {
        for ch in s.chars() {
            c.handle_key(key(KeyCode::Char(ch)));
        }
    }

    #[test]
    fn typing_and_sending() {
        let mut c = Composer::new();
        typ(&mut c, "a@x.org, b@y.org");
        c.handle_key(key(KeyCode::Tab));
        typ(&mut c, "Salut");
        c.handle_key(key(KeyCode::Tab));
        typ(&mut c, "Coucou");
        let out = c.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
        assert_eq!(
            out,
            Outcome::Send(Draft {
                to: vec!["a@x.org".into(), "b@y.org".into()],
                subject: "Salut".into(),
                body: "Coucou".into()
            })
        );
    }

    #[test]
    fn refuses_missing_or_bad_recipient() {
        let mut c = Composer::new();
        assert!(matches!(
            c.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)),
            Outcome::Invalid(_)
        ));
        typ(&mut c, "pas-une-adresse");
        assert!(matches!(
            c.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)),
            Outcome::Invalid(_)
        ));
    }

    #[test]
    fn reply_prefills() {
        let m = Message {
            id: MessageId("1".into()),
            from: "bob@x.org".into(),
            to: vec![],
            subject: "Idée".into(),
            body: "ligne 1\nligne 2".into(),
            read: true,
        };
        let c = Composer::reply_to(&m);
        assert_eq!(c.to, "bob@x.org");
        assert_eq!(c.subject, "Re: Idée");
        assert!(c.body.contains("> ligne 2"));
        assert_eq!(c.focus(), Field::Body);
    }
}
