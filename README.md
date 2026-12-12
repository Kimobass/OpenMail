# OpenMail

Interface mail **libre, gratuite et modulable**, écrite en Rust.

## Architecture

| Crate | Rôle |
|---|---|
| `openmail-core` | Modèles (`Message`, `Folder`) et trait `MailBackend` que chaque protocole implémente (IMAP, JMAP, Maildir…). Un backend de démo en mémoire est fourni. |
| `openmail-plugin` | Système de modules : trait `Plugin` + `PluginRegistry`. Un module peut étiqueter ou masquer des messages. Exemple : `KeywordTagger`. |
| `openmail-tui` | Interface terminal (ratatui). Binaire `openmail`. |

## Démarrer

```bash
cargo run -p openmail-tui
```

`↑`/`↓` (ou `j`/`k`) pour naviguer, `q` pour quitter.

## Feuille de route

- [ ] Backend IMAP/SMTP
- [ ] Configuration des comptes (fichier TOML)
- [ ] Chargement de modules dynamiques (WASM)
- [ ] Composition et envoi de mails

## Licence

[MIT](LICENSE)
