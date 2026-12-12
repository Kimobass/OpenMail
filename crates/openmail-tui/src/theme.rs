//! Thème visuel d'OpenMail — voir `docs/CHARTE_GRAPHIQUE.md`.

use ratatui::style::{Color, Modifier, Style};

pub const ENCRE: Color = Color::Rgb(0x14, 0x18, 0x1F);
pub const ARDOISE: Color = Color::Rgb(0x1E, 0x24, 0x30);
pub const NUAGE: Color = Color::Rgb(0xE6, 0xEA, 0xF0);
pub const BRUME: Color = Color::Rgb(0x8B, 0x95, 0xA7);
pub const SARCELLE: Color = Color::Rgb(0x2E, 0xC4, 0xB6);
pub const AMBRE: Color = Color::Rgb(0xFF, 0xB7, 0x03);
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
