# OpenMail

Interface mail **libre, gratuite et modulable**, écrite en Rust.

## Architecture

| Crate | Rôle |
|---|---|
| `openmail-core` | Modèles (`Message`, `Folder`) et trait `MailBackend` que chaque protocole implémente (IMAP, JMAP, Maildir…). Un backend de démo en mémoire est fourni. |
| `openmail-plugin` | Système de modules : trait `Plugin` + `PluginRegistry`. Un module peut étiqueter ou masquer des messages. Exemple : `KeywordTagger`. |
| `openmail-net` | Backends réseau : `ImapBackend` (lecture, TLS) et `SmtpSender` (envoi). |
| `openmail-tui` | Interface terminal (ratatui). Binaire `openmail`. |

## Démarrer

```bash
cargo run -p openmail-tui
```

`↑`/`↓` (ou `j`/`k`) pour naviguer, `q` pour quitter.

Sans configuration, OpenMail démarre en **mode démo**. Pour brancher un vrai compte :

1. copier `config.example.toml` dans `~/.config/openmail/config.toml` et l'adapter ;
2. mettre le mot de passe dans la variable `OPENMAIL_PASSWORD` (jamais dans le fichier).

## Feuille de route

- [x] Backend IMAP/SMTP
- [ ] Fenêtre de composition dans l'interface
- [x] Configuration des comptes (fichier TOML)
- [ ] Chargement de modules dynamiques (WASM)
- [ ] Composition et envoi de mails

## Charte graphique

Couleurs, logo et règles d'interface : [docs/CHARTE_GRAPHIQUE.md](docs/CHARTE_GRAPHIQUE.md).

## Licence

[MIT](LICENSE)
