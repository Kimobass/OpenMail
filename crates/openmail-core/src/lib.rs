//! Cœur d'OpenMail : modèles de données et trait `MailBackend`.
//!
//! Un backend (IMAP, JMAP, Maildir, démo en mémoire…) implémente `MailBackend`
//! ; l'interface ne parle qu'à ce trait.

use std::fmt;

/// Identifiant opaque d'un message, propre au backend.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MessageId(pub String);

/// Un message mail (version simplifiée pour démarrer).
#[derive(Debug, Clone)]
pub struct Message {
    pub id: MessageId,
    pub from: String,
    pub to: Vec<String>,
    pub subject: String,
    pub body: String,
    pub read: bool,
}

/// Un dossier (Boîte de réception, Envoyés…).
#[derive(Debug, Clone)]
pub struct Folder {
    pub name: String,
    pub unread: usize,
}

/// Erreurs renvoyées par un backend.
#[derive(Debug)]
pub enum MailError {
    NotFound(String),
    Backend(String),
}

impl fmt::Display for MailError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MailError::NotFound(what) => write!(f, "introuvable : {what}"),
            MailError::Backend(msg) => write!(f, "erreur du backend : {msg}"),
        }
    }
}

impl std::error::Error for MailError {}

pub type Result<T> = std::result::Result<T, MailError>;

/// Source de mails. Chaque protocole est un module indépendant qui implémente ce trait.
pub trait MailBackend {
    fn name(&self) -> &str;
    fn folders(&mut self) -> Result<Vec<Folder>>;
    fn messages(&mut self, folder: &str) -> Result<Vec<Message>>;
    fn mark_read(&mut self, folder: &str, id: &MessageId) -> Result<()>;
}

/// Un brouillon prêt à être envoyé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub to: Vec<String>,
    pub subject: String,
    pub body: String,
}

/// Envoi de mails (SMTP, API…). Séparé de la lecture pour pouvoir combiner librement les modules.
pub trait MailSender {
    fn send(&self, draft: &Draft) -> Result<()>;
}

/// Backend en mémoire, utile pour la démo et les tests.
pub struct MemoryBackend {
    inbox: Vec<Message>,
}

impl MemoryBackend {
    pub fn demo() -> Self {
        let msg = |n: u32, from: &str, subject: &str, body: &str| Message {
            id: MessageId(n.to_string()),
            from: from.into(),
            to: vec!["moi@example.org".into()],
            subject: subject.into(),
            body: body.into(),
            read: false,
        };
        Self {
            inbox: vec![
                msg(
                    1,
                    "alice@example.org",
                    "Bienvenue sur OpenMail",
                    "Une interface mail libre et modulable, écrite en Rust.",
                ),
                msg(
                    2,
                    "bob@example.org",
                    "Idée de module",
                    "Et si on ajoutait un module de filtres anti-spam ?",
                ),
                msg(
                    3,
                    "carol@example.org",
                    "Réunion",
                    "On se voit jeudi pour parler de la roadmap.",
                ),
            ],
        }
    }
}

impl MailBackend for MemoryBackend {
    fn name(&self) -> &str {
        "mémoire (démo)"
    }

    fn folders(&mut self) -> Result<Vec<Folder>> {
        Ok(vec![Folder {
            name: "INBOX".into(),
            unread: self.inbox.iter().filter(|m| !m.read).count(),
        }])
    }

    fn messages(&mut self, folder: &str) -> Result<Vec<Message>> {
        match folder {
            "INBOX" => Ok(self.inbox.clone()),
            other => Err(MailError::NotFound(other.into())),
        }
    }

    fn mark_read(&mut self, folder: &str, id: &MessageId) -> Result<()> {
        if folder != "INBOX" {
            return Err(MailError::NotFound(folder.into()));
        }
        let msg = self
            .inbox
            .iter_mut()
            .find(|m| &m.id == id)
            .ok_or_else(|| MailError::NotFound(id.0.clone()))?;
        msg.read = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_read_updates_unread_count() {
        let mut b = MemoryBackend::demo();
        assert_eq!(b.folders().unwrap()[0].unread, 3);
        b.mark_read("INBOX", &MessageId("1".into())).unwrap();
        assert_eq!(b.folders().unwrap()[0].unread, 2);
    }
}
