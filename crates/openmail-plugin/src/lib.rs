//! Système de modules d'OpenMail.
//!
//! Un module réagit aux événements (message reçu, message ouvert…) et peut
//! transformer les messages ou ajouter des étiquettes. Les modules sont
//! enregistrés dans un `PluginRegistry` et appelés dans l'ordre.

use openmail_core::Message;

/// Ce qu'un module peut faire d'un message entrant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Keep,
    Tag(String),
    Hide,
}

pub trait Plugin {
    fn name(&self) -> &str;
    /// Appelé pour chaque message affiché ou reçu.
    fn on_message(&self, _msg: &Message) -> Action {
        Action::Keep
    }
}

#[derive(Default)]
pub struct PluginRegistry {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    pub fn names(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.name()).collect()
    }

    /// Passe le message à tous les modules ; renvoie les étiquettes, ou `None` s'il doit être masqué.
    pub fn process(&self, msg: &Message) -> Option<Vec<String>> {
        let mut tags = Vec::new();
        for p in &self.plugins {
            match p.on_message(msg) {
                Action::Keep => {}
                Action::Tag(t) => tags.push(t),
                Action::Hide => return None,
            }
        }
        Some(tags)
    }
}

/// Module d'exemple : étiquette les messages dont le sujet contient un mot-clé.
pub struct KeywordTagger {
    pub keyword: String,
    pub tag: String,
}

impl Plugin for KeywordTagger {
    fn name(&self) -> &str {
        "keyword-tagger"
    }

    fn on_message(&self, msg: &Message) -> Action {
        if msg
            .subject
            .to_lowercase()
            .contains(&self.keyword.to_lowercase())
        {
            Action::Tag(self.tag.clone())
        } else {
            Action::Keep
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openmail_core::{MailBackend, MemoryBackend};

    #[test]
    fn keyword_tagger_tags_matching_subject() {
        let mut reg = PluginRegistry::new();
        reg.register(Box::new(KeywordTagger {
            keyword: "module".into(),
            tag: "idée".into(),
        }));
        let msgs = MemoryBackend::demo().messages("INBOX").unwrap();
        assert_eq!(reg.process(&msgs[1]), Some(vec!["idée".to_string()]));
        assert_eq!(reg.process(&msgs[0]), Some(vec![]));
    }
}
