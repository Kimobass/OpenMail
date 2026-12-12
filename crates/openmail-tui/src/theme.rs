//! Thème visuel d'OpenMail, identité « Par avion » (version nuit pour le terminal).
//! Voir `docs/CHARTE_GRAPHIQUE.md` et `docs/charte/index.html`.
//! ENCRE = Marine, SARCELLE = Cobalt éclairci, AMBRE = Rouge postal éclairci.

use ratatui::style::{Color, Modifier, Style};

pub const ENCRE: Color = Color::Rgb(0x0D, 0x1A, 0x4A);
pub const ARDOISE: Color = Color::Rgb(0x16, 0x24, 0x5E);
pub const NUAGE: Color = Color::Rgb(0xEA, 0xF0, 0xFF);
pub const BRUME: Color = Color::Rgb(0x7B, 0x88, 0xB8);
pub const SARCELLE: Color = Color::Rgb(0x8F, 0xA2, 0xFF);
pub const AMBRE: Color = Color::Rgb(0xFF, 0x7A, 0x66);
pub const CORAIL: Color = Color::Rgb(0xEF, 0x47, 0x6F);
pub const MENTHE: Color = Color::Rgb(0x6B, 0xD4, 0x9A);

pub fn base() -> Style {
    Style::default().fg(NUAGE).bg(ENCRE)
}
pub fn border_active() -> Style {
    Style::default().fg(SARCELLE)
}
pub fn border_inactive() -> Style {
    Style::default().fg(BRUME)
}
pub fn title() -> Style {
    Style::default().fg(SARCELLE).add_modifier(Modifier::BOLD)
}
pub fn unread() -> Style {
    Style::default().fg(NUAGE).add_modifier(Modifier::BOLD)
}
pub fn read() -> Style {
    Style::default().fg(BRUME)
}
pub fn unread_marker() -> Style {
    Style::default().fg(AMBRE)
}
pub fn tag() -> Style {
    Style::default().fg(AMBRE)
}
pub fn selected() -> Style {
    Style::default().bg(ARDOISE).add_modifier(Modifier::BOLD)
}
pub fn success() -> Style {
    Style::default().fg(MENTHE)
}
pub fn error() -> Style {
    Style::default().fg(CORAIL)
}
