//! The source engraving, terminal output and launcher share one glyph grid.
use crate::VAY;
use eframe::egui;
use std::io::{self, IsTerminal, Write};

const COPPER: [u8; 3] = [215, 135, 95];
const TEAL: [u8; 3] = [95, 175, 175];
const CELL: [usize; 2] = [10, 16];
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Column where each row switches from ANSI 173 to ANSI 73.
const Y_START: [usize; 20] = [
    41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 42, 43, 43, 43, 43, 42, 41, 40,
];
pub const ASPECT: f32 = 680. / 320.;

fn rows() -> impl Iterator<Item = &'static str> {
    VAY.trim_matches('\n').lines()
}

fn terminal(colored: bool) -> String {
    let mut out = String::new();
    for (row, line) in rows().enumerate() {
        if colored {
            let split = line.char_indices().nth(Y_START[row]).unwrap().0;
            let (left, right) = line.split_at(split);
            out.push_str("\x1b[38;5;173m");
            out.push_str(left);
            out.push_str("\x1b[38;5;73m");
            out.push_str(right);
            out.push_str("\x1b[0m");
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "\n──[ VAY ENGINE  /  v{VERSION} ]──[ VAY STUDIOS ]──\n"
    ));
    out
}

pub fn print(explicit: bool) -> io::Result<()> {
    let stdout = io::stdout();
    let tty = stdout.is_terminal();
    if !explicit && !tty {
        return Ok(());
    }
    let term = std::env::var("TERM").unwrap_or_default();
    let color = tty
        && term != "dumb"
        && std::env::var_os("NO_COLOR").is_none()
        && (!cfg!(windows)
            || std::env::var_os("WT_SESSION").is_some()
            || term.contains("xterm")
            || std::env::var_os("ANSICON").is_some());
    stdout.lock().write_all(terminal(color).as_bytes())
}

// Model the terminal block and 75% shade directly to avoid font substitution.
pub fn pixels() -> egui::ColorImage {
    let [cw, ch] = CELL;
    let width = rows().map(|l| l.chars().count()).max().unwrap() * cw;
    let height = rows().count() * ch;
    let mut image = egui::ColorImage::new([width, height], egui::Color32::TRANSPARENT);
    for (row, line) in rows().enumerate() {
        for (col, glyph) in line.chars().enumerate() {
            let [r, g, b] = if col < Y_START[row] { COPPER } else { TEAL };
            for y in 0..ch {
                for x in 0..cw {
                    if glyph != ' ' {
                        let shade = match glyph {
                            '█' => 1.0,
                            '▓' if (x + 2 * (y % 2)) % 4 == 0 => 0.14,
                            '▓' if y == ch - 1 => 0.46,
                            '▓' => 0.82,
                            _ => continue,
                        };
                        let scale = |v: u8| (v as f32 * shade) as u8;
                        image[(col * cw + x, row * ch + y)] =
                            egui::Color32::from_rgb(scale(r), scale(g), scale(b));
                    }
                }
            }
        }
    }
    image
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_matches_source_and_colors_reset() {
        assert_eq!(rows().count(), Y_START.len());
        assert_eq!(pixels().size, [680, 320]);
        let plain = terminal(false);
        assert!(plain.starts_with(VAY.trim_matches('\n')));
        assert!(!plain.contains('\x1b'));
        let ansi = terminal(true);
        assert_eq!(ansi.matches("\x1b[0m").count(), 20);
        assert_eq!(
            ansi.replace("\x1b[38;5;173m", "")
                .replace("\x1b[38;5;73m", "")
                .replace("\x1b[0m", ""),
            plain
        );
        for line in rows() {
            assert!(line.chars().all(|c| " █▓".contains(c)));
        }
    }
    #[test]
    fn both_halves_render() {
        let p = pixels();
        assert!(p[(0, 0)].r() > p[(0, 0)].g());
        assert!(p[(410, 0)].g() > p[(410, 0)].r());
        assert_eq!(p[(150, 0)].a(), 0);
    }
}
