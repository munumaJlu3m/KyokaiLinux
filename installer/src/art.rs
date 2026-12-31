use crate::theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

pub const SKYLINE_POLE_ART: &[&str] = &[
    "          ╷           ───┬───           ╷           ",
    "          │ ╲            │            ╱ │           ",
    "   ───────┼──┴───────────┼───────────┴──┼───────    ",
    "          │   ╲          │          ╱   │           ",
    "   ───────┼────┴───┬─────┼─────┬───┴────┼───────    ",
    "          │        │     │     │        │           ",
    "          │   ╭────┴─────┼─────┴────╮   │           ",
    "    ▄▄▄▄▄ │   │ ▄  ▄     │     ▄  ▄ │   │ ▄▄▄▄▄▄    ",
    "   █ ▄ ▄ █│ ▄▄█▄▄▄▄▄▄▄   │   ▄▄▄▄▄▄▄█▄▄ │█ ▄  ▄ █   ",
    "   █ ▀ ▄ █│█ ▄   ▄   █   │   █ ▄ ▄   ▄ █│█    ▀ █   ",
    "   █▄▄▄▄▄█│█    ▄    █   │   █   ▄     █│█▄▄▄▄▄▄█   ",
    "  ████████│█▄ ▄   ▄ ▄█   │   █▄ ▄   ▄ ▄█│████████   ",
    "  ████████│███████████   │   ███████████│████████   ",
    "  ▀▀▀▀▀▀▀▀┴▀▀▀▀▀▀▀▀▀▀▀───┴───▀▀▀▀▀▀▀▀▀▀▀┴▀▀▀▀▀▀▀▀   ",
];

pub const TOWER_ART: &[&str] = &[
    "      ▄      ",
    "     ╱█╲     ",
    "  ───┼█┼───  ",
    "     │█│     ",
    " ────┼█┼──── ",
    "    ╱│█│╲    ",
    "   ╱ │█│ ╲   ",
    "  ───┴█┴───  ",
    "     █▓█     ",
    "    █▓▓▓█    ",
    "   █▀▀▀▀▀█   ",
    "  █████████  ",
];

pub const MONITOR_ART: &[&str] = &[
    " ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄ ",
    " █ ░░░░░░░░░░░ █ ",
    " █ ░ 境界 :: █ █ ",
    " █ ░ ─────── ░ █ ",
    " █ ░░░░░░░░░░░ █ ",
    " ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀ ",
    "      ▀███▀      ",
    "    ▄▄█████▄▄    ",
];

pub const TITLE_BANNER: &[&str] = &[
    "█  █ █  █  ▄▄▄  █  █  ▄▄▄  █   ╭────╮",
    "█▄▀  ▀▄▄█ █   █ █▄▀  █▄▄█  █   │境界│",
    "█ ▀▄  ▄▄▀ ▀▄▄▄▀ █ ▀▄ █  █  █   ╰────╯",
];

pub fn render_skyline_lines(tick: u64) -> Vec<Line<'static>> {
    let pulse_on = (tick / 6) % 2 == 0;
    let blink_idx = (tick / 11) % 3;
    let mut lines = Vec::with_capacity(SKYLINE_POLE_ART.len());
    for (row_idx, raw) in SKYLINE_POLE_ART.iter().enumerate() {
        let mut spans = Vec::new();
        for (col_idx, ch) in raw.chars().enumerate() {
            let style = match ch {
                '╷' if row_idx == 0 => {
                    if pulse_on {
                        Style::default().fg(theme::ACCENT_GLOW)
                    } else {
                        Style::default().fg(theme::ACCENT)
                    }
                }
                '─' | '╱' | '╲' | '╭' | '╮' | '┴' | '┬' => {
                    if (col_idx + tick as usize) % 29 == 0 && row_idx < 5 {
                        Style::default().fg(theme::BORDER_ACTIVE)
                    } else {
                        Style::default().fg(theme::WIRE)
                    }
                }
                '│' | '┼' | '╷' => Style::default().fg(theme::POLE),
                '▄' | '▀' if row_idx >= 8 && row_idx <= 11 => {
                    let seed = (row_idx * 7 + col_idx * 3) % 5;
                    if seed == blink_idx as usize {
                        Style::default().fg(theme::WINDOW_LIT)
                    } else if seed % 2 == 0 {
                        Style::default().fg(theme::WINDOW_DIM)
                    } else {
                        Style::default().fg(theme::BORDER)
                    }
                }
                '█' | '▄' | '▀' => Style::default().fg(theme::SURFACE),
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
    for (r, raw) in art.iter().enumerate() {
        let mut spans = Vec::new();
        for (c, ch) in raw.chars().enumerate() {
            let style = match ch {
                '─' | '╱' | '╲' => Style::default().fg(theme::WIRE),
                '│' | '┼' | '┴' => Style::default().fg(theme::POLE),
                '░' => {
                    if (r + c + tick as usize) % 13 == 0 {
                        Style::default().fg(theme::WIRE)
                    } else {
                        Style::default().fg(theme::WIRE_DIM)
                    }
                }
                '▓' => Style::default().fg(theme::ACCENT),
                '境' | '界' => Style::default().fg(theme::PHOSPHOR),
                '▄' if r == 0 && art.len() == TOWER_ART.len() => {
                    if pulse {
                        Style::default().fg(theme::ACCENT_GLOW)
                    } else {
                        Style::default().fg(theme::ACCENT)
                    }
                }
                _ => Style::default().fg(theme::TEXT_DIM),
            };
            spans.push(Span::styled(ch.to_string(), style));
        }
        lines.push(Line::from(spans));
    }
    lines
}

pub fn render_overhead_wires(area: Rect, buf: &mut Buffer, tick: u64) {
    if area.width < 12 || area.height < 2 {
        return;
    }
    let w = area.width as usize;
    let pole_a = w / 6;
    let pole_b = w * 5 / 6;
    let mut line_top = vec![' '; w];
    let mut line_bot = vec![' '; w];
    for x in 0..w {
        let dist_a = x.abs_diff(pole_a);
        let dist_b = x.abs_diff(pole_b);
        let span_mid = (pole_a + pole_b) / 2;
        let in_span = x > pole_a && x < pole_b;
        let sag = if in_span {
            let half = (pole_b - pole_a).max(2) / 2;
            let rel = x.abs_diff(span_mid);
            rel < half * 3 / 4
        } else {
            false
        };
        if dist_a == 0 || dist_b == 0 {
            line_top[x] = '┼';
            line_bot[x] = '┼';
        } else if sag {
            line_top[x] = ' ';
            line_bot[x] = '─';
        } else {
            line_top[x] = '─';
            line_bot[x] = ' ';
        }
    }
    let y0 = area.y;
    let y1 = area.y + 1;
    let glint = (tick as usize) % w;
    for x in 0..w {
        let cx = area.x + x as u16;
        let ch0 = line_top[x];
        if ch0 != ' ' {
            let fg = if ch0 == '┼' {
                theme::POLE
            } else if x == glint {
                theme::BORDER_ACTIVE
            } else {
                theme::WIRE_DIM
            };
            buf[(cx, y0)].set_char(ch0).set_fg(fg).set_bg(theme::BG);
        }
        let ch1 = line_bot[x];
        if ch1 != ' ' {
            let fg = if ch1 == '┼' {
                theme::ACCENT
            } else if (x + w / 2) % w == glint {
                theme::PHOSPHOR
            } else {
                theme::WIRE
            };
            buf[(cx, y1)].set_char(ch1).set_fg(fg).set_bg(theme::BG);
        }
    }
}

pub fn render_rooftops_footer(area: Rect, buf: &mut Buffer, tick: u64) {
    if area.width < 16 || area.height == 0 {
        return;
    }
    let w = area.width as usize;
    let pattern = "▁▂▃▄▄▃▂▁▁▃▅▅▅▃▁▁▂▄▆▆▄▂▁▁▃▄▃▁▁";
    let chars: Vec<char> = pattern.chars().collect();
    let blink = (tick / 9) as usize;
    for x in 0..w {
        let ch = chars[x % chars.len()];
        let fg = if (ch == '▅' || ch == '▆') && (x + blink) % 17 == 0 {
            theme::WINDOW_DIM
        } else {
            theme::SURFACE
        };
        buf[(area.x + x as u16, area.y)]
            .set_char(ch)
            .set_fg(fg)
            .set_bg(theme::BG);
    }
}
