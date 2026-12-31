use crate::theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

pub const EMBLEM_ART: &[&str] = &[
    "      ┌───────┬───────┐      ",
    "      │       │       │      ",
    "      │       │       │      ",
    "──────┼───────◈───────┼──────",
    "      │       │       │      ",
    "      │       │       │      ",
    "      └───────┴───────┘      ",
];

pub const NODE_ART: &[&str] = &[
    "  ┌───┬───┐  ",
    "  │   │   │  ",
    "──┼───◈───┼──",
    "  │   │   │  ",
    "  └───┴───┘  ",
];

pub const TOWER_ART: &[&str] = &[
    "    ╷    ",
    "  ──┼──  ",
    "    │    ",
    "────◈────",
    "    │    ",
    "   ╱│╲   ",
    "  ┴─┴─┴  ",
];

pub const TITLE_WORDMARK: &str = "Kyōkai [境界]";

pub fn render_emblem_lines(tick: u64) -> Vec<Line<'static>> {
    let pulse = (tick / 6) % 2 == 0;
    let glint = (tick as usize) % 29;
    let mut lines = Vec::with_capacity(EMBLEM_ART.len());
    for (row_idx, raw) in EMBLEM_ART.iter().enumerate() {
        let mut spans = Vec::new();
        for (col_idx, ch) in raw.chars().enumerate() {
            let style = match ch {
                '◈' => {
                    if pulse {
                        Style::default().fg(theme::ACCENT_GLOW)
                    } else {
                        Style::default().fg(theme::ACCENT)
                    }
                }
                '─' if row_idx == 3 => {
                    if col_idx == glint || col_idx == 28 - glint {
                        Style::default().fg(theme::TEXT_BRIGHT)
                    } else {
                        Style::default().fg(theme::BORDER_ACTIVE)
                    }
                }
                '┼' => Style::default().fg(theme::TEXT),
                '│' | '├' | '┤' | '┬' | '┴' | '┌' | '┐' | '└' | '┘' | '─' => {
                    Style::default().fg(theme::WIRE)
                }
                _ => Style::default().fg(theme::BG),
            };
            spans.push(Span::styled(ch.to_string(), style));
        }
        lines.push(Line::from(spans));
    }
    lines
}

pub fn render_mini_art(art: &[&str], tick: u64) -> Vec<Line<'static>> {
    let pulse = (tick / 5) % 2 == 0;
    let mut lines = Vec::with_capacity(art.len());
    for raw in art {
        let mut spans = Vec::new();
        for ch in raw.chars() {
            let style = match ch {
                '◈' | '╷' => {
                    if pulse {
                        Style::default().fg(theme::ACCENT_GLOW)
                    } else {
                        Style::default().fg(theme::ACCENT)
                    }
                }
                '┼' => Style::default().fg(theme::TEXT),
                '─' | '│' | '┌' | '┐' | '└' | '┘' | '┬' | '┴' | '╱' | '╲' => {
                    Style::default().fg(theme::WIRE)
                }
                _ => Style::default().fg(theme::BG),
            };
            spans.push(Span::styled(ch.to_string(), style));
        }
        lines.push(Line::from(spans));
    }
    lines
}

pub fn render_horizon_line(area: Rect, buf: &mut Buffer, tick: u64) {
    if area.width < 12 || area.height == 0 {
        return;
    }
    let w = area.width as usize;
    let mid = w / 2;
    let glint = (tick as usize) % w;
    for x in 0..w {
        let ch = if x == mid {
            '◈'
        } else if x == w / 6 || x == w * 5 / 6 {
            '┼'
        } else {
            '─'
        };
        let fg = if x == mid {
            if (tick / 6) % 2 == 0 {
                theme::ACCENT_GLOW
            } else {
                theme::ACCENT
            }
        } else if x == glint {
            theme::BORDER_ACTIVE
        } else {
            theme::WIRE_DIM
        };
        buf[(area.x + x as u16, area.y)]
            .set_char(ch)
            .set_fg(fg)
            .set_bg(theme::BG);
    }
}

pub fn render_footer_axis(area: Rect, buf: &mut Buffer) {
    if area.width < 12 || area.height == 0 {
        return;
    }
    let w = area.width as usize;
    let mid = w / 2;
    for x in 0..w {
        let ch = if x == mid { '┴' } else { '─' };
        buf[(area.x + x as u16, area.y)]
            .set_char(ch)
            .set_fg(theme::WIRE_DIM)
            .set_bg(theme::BG);
    }
}
