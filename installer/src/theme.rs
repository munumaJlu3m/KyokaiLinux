use ratatui::style::{Color, Modifier, Style};

pub const BG: Color = Color::Black;
pub const FG: Color = Color::White;
pub const DIM: Color = Color::DarkGray;
pub const GRAY: Color = Color::Gray;
pub const BORDER: Color = Color::Gray;

pub fn base() -> Style {
    Style::default().fg(FG).bg(BG)
}

pub fn bar() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::White)
        .add_modifier(Modifier::BOLD)
}

pub fn title() -> Style {
    Style::default().fg(FG).bg(BG).add_modifier(Modifier::BOLD)
}

pub fn dim() -> Style {
    Style::default().fg(DIM).bg(BG)
}

pub fn muted() -> Style {
    Style::default().fg(GRAY).bg(BG)
}

pub fn selected() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::White)
        .add_modifier(Modifier::BOLD)
}

pub fn border() -> Style {
    Style::default().fg(BORDER).bg(BG)
}
