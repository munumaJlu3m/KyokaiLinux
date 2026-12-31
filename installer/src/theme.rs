use ratatui::style::{Color, Modifier, Style};

pub const BG: Color = Color::Rgb(10, 11, 16);
pub const SURFACE: Color = Color::Rgb(17, 19, 27);
pub const PANEL: Color = Color::Rgb(13, 15, 22);
pub const BORDER: Color = Color::Rgb(46, 52, 68);
pub const BORDER_ACTIVE: Color = Color::Rgb(126, 140, 168);
pub const WIRE: Color = Color::Rgb(74, 82, 106);
pub const WIRE_DIM: Color = Color::Rgb(38, 43, 58);
pub const POLE: Color = Color::Rgb(92, 98, 118);
pub const WINDOW_LIT: Color = Color::Rgb(194, 155, 89);
pub const WINDOW_DIM: Color = Color::Rgb(84, 72, 56);
pub const TEXT: Color = Color::Rgb(207, 214, 230);
pub const TEXT_BRIGHT: Color = Color::Rgb(232, 236, 245);
pub const TEXT_DIM: Color = Color::Rgb(104, 112, 134);
pub const ACCENT: Color = Color::Rgb(168, 59, 74);
pub const ACCENT_GLOW: Color = Color::Rgb(210, 82, 98);
pub const PHOSPHOR: Color = Color::Rgb(111, 163, 136);
pub const AMBER: Color = Color::Rgb(194, 155, 89);
pub const SELECT_BG: Color = Color::Rgb(29, 34, 48);
pub const BADGE_BG: Color = Color::Rgb(34, 24, 30);

pub fn base() -> Style {
    Style::default().fg(TEXT).bg(BG)
}

pub fn surface() -> Style {
    Style::default().fg(TEXT).bg(SURFACE)
}

pub fn panel() -> Style {
    Style::default().fg(TEXT).bg(PANEL)
}

pub fn dim() -> Style {
    Style::default().fg(TEXT_DIM)
}

pub fn bright() -> Style {
    Style::default().fg(TEXT_BRIGHT).add_modifier(Modifier::BOLD)
}

pub fn accent() -> Style {
    Style::default().fg(ACCENT_GLOW).add_modifier(Modifier::BOLD)
}

pub fn phosphor() -> Style {
    Style::default().fg(PHOSPHOR)
}

pub fn amber() -> Style {
    Style::default().fg(AMBER)
}

pub fn selected() -> Style {
    Style::default()
        .fg(TEXT_BRIGHT)
        .bg(SELECT_BG)
        .add_modifier(Modifier::BOLD)
}

pub fn border(active: bool) -> Style {
    if active {
        Style::default().fg(BORDER_ACTIVE)
    } else {
        Style::default().fg(BORDER)
    }
}
