//! Lecture de la configuration du compte (`~/.config/openmail/config.toml`).
//!
//! Le mot de passe n'est jamais écrit dans le fichier : on indique le nom
//! d'une variable d'environnement qui le contient.

use openmail_net::ServerConfig;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub email: String,
    pub username: Option<String>,
    /// Nom de la variable d'environnement contenant le mot de passe.
    #[serde(default = "default_password_env")]
    pub password_env: String,
    pub imap: Server,
    /// Utilisé par la future fenêtre de composition (envoi).
    #[allow(dead_code)]
    pub smtp: Option<Server>,
}

#[derive(Debug, Deserialize)]
pub struct Server {
    pub host: String,
    pub port: u16,
}

fn default_password_env() -> String {
    "OPENMAIL_PASSWORD".into()
}

pub fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("openmail").join("config.toml"))
}

/// `Ok(None)` si aucun fichier : l'appli démarre alors en mode démo.
pub fn load() -> Result<Option<Config>, String> {
    let Some(p) = path() else { return Ok(None) };
    match std::fs::read_to_string(&p) {
        Ok(s) => parse(&s).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{} : {e}", p.display())),
    }
}

pub fn parse(s: &str) -> Result<Config, String> {
    toml::from_str(s).map_err(|e| format!("configuration invalide : {e}"))
}

impl Config {
    pub fn server(&self, s: &Server) -> Result<ServerConfig, String> {
        let password = std::env::var(&self.password_env)
            .map_err(|_| format!("variable d'environnement {} absente", self.password_env))?;
        Ok(ServerConfig {
            host: s.host.clone(),
            port: s.port,
            username: self.username.clone().unwrap_or_else(|| self.email.clone()),
            password,
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_example() {
        let c = super::parse(include_str!("../../../config.example.toml")).unwrap();
        assert_eq!(c.imap.port, 993);
        assert_eq!(c.password_env, "OPENMAIL_PASSWORD");
    }
}
