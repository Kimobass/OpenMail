//! Backends réseau : `ImapBackend` (lecture) et `SmtpSender` (envoi), tous deux en TLS (rustls).

use imap::{ImapConnection, Session};
use lettre::{
    message::Mailbox, transport::smtp::authentication::Credentials, SmtpTransport, Transport,
};
use mail_parser::MessageParser;
use openmail_core::{
    Draft, Folder, MailBackend, MailError, MailSender, Message, MessageId, Result,
};

/// Nombre de messages récents chargés par dossier.
const FETCH_LIMIT: u32 = 50;

fn backend_err(e: impl std::fmt::Display) -> MailError {
    MailError::Backend(e.to_string())
}

/// Paramètres de connexion à un serveur.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

pub struct ImapBackend {
    label: String,
    session: Session<Box<dyn ImapConnection>>,
}

impl ImapBackend {
    pub fn connect(cfg: &ServerConfig) -> Result<Self> {
        let client = imap::ClientBuilder::new(&cfg.host, cfg.port)
            .connect()
            .map_err(backend_err)?;
        let session = client
            .login(&cfg.username, &cfg.password)
            .map_err(|(e, _)| backend_err(format!("connexion refusée : {e}")))?;
        Ok(Self {
            label: format!("IMAP {}", cfg.host),
            session,
        })
    }
}

impl MailBackend for ImapBackend {
    fn name(&self) -> &str {
        &self.label
    }

    fn folders(&mut self) -> Result<Vec<Folder>> {
        let names = self.session.list(None, Some("*")).map_err(backend_err)?;
        let names: Vec<String> = names.iter().map(|n| n.name().to_string()).collect();
        let mut folders = Vec::new();
        for name in names {
            let unread = self
                .session
                .status(&name, "(UNSEEN)")
                .ok()
                .and_then(|m| m.unseen)
                .unwrap_or(0) as usize;
            folders.push(Folder { name, unread });
        }
        Ok(folders)
    }

    fn messages(&mut self, folder: &str) -> Result<Vec<Message>> {
        let mailbox = self.session.select(folder).map_err(backend_err)?;
        if mailbox.exists == 0 {
            return Ok(Vec::new());
        }
        let first = mailbox.exists.saturating_sub(FETCH_LIMIT - 1).max(1);
        let range = format!("{first}:{}", mailbox.exists);
        // BODY.PEEK : lire sans marquer comme lu.
        let fetches = self
            .session
            .fetch(range, "(UID FLAGS BODY.PEEK[])")
            .map_err(backend_err)?;
        let parser = MessageParser::default();
        let mut out = Vec::new();
        for f in fetches.iter() {
            let (Some(uid), Some(raw)) = (f.uid, f.body()) else {
                continue;
            };
            let Some(parsed) = parser.parse(raw) else {
                continue;
            };
            let addr = |a: Option<&mail_parser::Address>| -> Vec<String> {
                a.map(|a| {
                    a.iter()
                        .filter_map(|x| x.address().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
            };
            out.push(Message {
                id: MessageId(uid.to_string()),
                from: addr(parsed.from()).into_iter().next().unwrap_or_default(),
                to: addr(parsed.to()),
                subject: parsed.subject().unwrap_or("(sans objet)").to_string(),
                body: parsed
                    .body_text(0)
                    .map(|b| b.into_owned())
                    .unwrap_or_default(),
                read: f
                    .flags()
                    .iter()
                    .any(|fl| matches!(fl, imap::types::Flag::Seen)),
            });
        }
        out.reverse(); // plus récents en premier
        Ok(out)
    }

    fn mark_read(&mut self, folder: &str, id: &MessageId) -> Result<()> {
        self.session.select(folder).map_err(backend_err)?;
        self.session
            .uid_store(&id.0, "+FLAGS (\\Seen)")
            .map_err(backend_err)?;
        Ok(())
    }
}

pub struct SmtpSender {
    from: Mailbox,
    transport: SmtpTransport,
}

impl SmtpSender {
    /// `from` : adresse de l'expéditeur. Port 465 = TLS direct, sinon STARTTLS.
    pub fn new(cfg: &ServerConfig, from: &str) -> Result<Self> {
        let builder = if cfg.port == 465 {
            SmtpTransport::relay(&cfg.host)
        } else {
            SmtpTransport::starttls_relay(&cfg.host)
        }
        .map_err(backend_err)?;
        let transport = builder
            .port(cfg.port)
            .credentials(Credentials::new(cfg.username.clone(), cfg.password.clone()))
            .build();
        Ok(Self {
            from: from.parse().map_err(backend_err)?,
            transport,
        })
    }

    fn build(&self, draft: &Draft) -> Result<lettre::Message> {
        build_message(&self.from, draft)
    }
}

fn build_message(from: &Mailbox, draft: &Draft) -> Result<lettre::Message> {
    let mut b = lettre::Message::builder()
        .from(from.clone())
        .subject(&draft.subject);
    if draft.to.is_empty() {
        return Err(MailError::Backend("aucun destinataire".into()));
    }
    for to in &draft.to {
        b = b.to(to.parse().map_err(backend_err)?);
    }
    b.body(draft.body.clone()).map_err(backend_err)
}

impl MailSender for SmtpSender {
    fn send(&self, draft: &Draft) -> Result<()> {
        let msg = self.build(draft)?;
        self.transport.send(&msg).map_err(backend_err)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_message() {
        let from: Mailbox = "moi@example.org".parse().unwrap();
        let d = Draft {
            to: vec!["toi@example.org".into()],
            subject: "Salut".into(),
            body: "Coucou".into(),
        };
        let raw = String::from_utf8(build_message(&from, &d).unwrap().formatted()).unwrap();
        assert!(raw.contains("Subject: Salut"));
        assert!(raw.contains("To: toi@example.org"));
    }

    #[test]
    fn rejects_empty_recipients() {
        let from: Mailbox = "moi@example.org".parse().unwrap();
        let d = Draft {
            to: vec![],
            subject: "x".into(),
            body: "y".into(),
        };
        assert!(build_message(&from, &d).is_err());
    }
}
