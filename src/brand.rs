//! The source engraving, terminal output and launcher share one glyph grid.
use crate::VAY;
use eframe::egui;
use std::io::{self, IsTerminal, Write};

const COPPER: [u8; 3] = [222, 149, 81];
const TEAL: [u8; 3] = [88, 185, 184];
const CELL: [usize; 2] = [10, 16];
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// The Y slopes right to the junction, then back to the left.
const Y_START: [usize; 14] = [25, 25, 26, 27, 28, 29, 30, 31, 32, 31, 30, 29, 28, 28];

fn rows() -> impl Iterator<Item = &'static str> {
    VAY.trim_matches('\n').lines()
}

fn terminal(colored: bool) -> String {
    let mut out = String::new();
    for (row, line) in rows().enumerate() {
        if colored {
            let mut previous = None;
            for (col, ch) in line.chars().enumerate() {
                let rgb = if col < Y_START[row] { COPPER } else { TEAL };
                if ch != ' ' && previous != Some(rgb) {
                    let [r, g, b] = rgb;
                    out.push_str(&format!("\x1b[38;2;{r};{g};{b}m"));
                    previous = Some(rgb);
                }
                out.push(ch);
            }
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

// Rasterize the six box-drawing characters directly. The editor needs no
// terminal font installed, and double strokes join even at fractional UI scales.
fn ink(ch: char, x: usize, y: usize) -> bool {
    let horizontal = matches!(y, 5 | 6 | 9 | 10);
    let vertical = matches!(x, 2 | 3 | 6 | 7);
    match ch {
        '█' => true,
        '═' => horizontal,
        '║' => vertical,
        '╔' | '╗' | '╚' | '╝' => {
            let x = if matches!(ch, '╗' | '╝') {
                9 - x
            } else {
                x
            };
            let y = if matches!(ch, '╚' | '╝') {
                15 - y
            } else {
                y
            };
            (x >= 2 && y >= 5 && (x <= 3 || y <= 6)) || (x >= 6 && y >= 9 && (x <= 7 || y <= 10))
        }
        _ => false,
    }
}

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
                    if ink(glyph, x, y) {
                        let shade = if glyph != '█' || y == 0 {
                            1.0
                        } else if y == ch - 1 {
                            0.53
                        } else if (x + y) % 3 == 0 {
                            0.74
                        } else {
                            0.91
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
        assert_eq!(pixels().size, [470, 224]);
        let plain = terminal(false);
        assert!(plain.starts_with(VAY.trim_matches('\n')));
        assert!(!plain.contains('\x1b'));
        let ansi = terminal(true);
        assert_eq!(ansi.matches("\x1b[0m").count(), 14);
        assert_eq!(
            ansi.replace("\x1b[38;2;222;149;81m", "")
                .replace("\x1b[38;2;88;185;184m", "")
                .replace("\x1b[0m", ""),
            plain
        );
        for (i, line) in rows().enumerate() {
            assert!(line.chars().all(|c| " █═║╔╗╚╝".contains(c)));
            assert_ne!(line.chars().nth(Y_START[i]), Some(' '));
        }
    }
    #[test]
    fn both_halves_render() {
        let p = pixels();
        assert!(p[(0, 0)].r() > p[(0, 0)].g());
        assert!(p[(250, 0)].g() > p[(250, 0)].r());
        assert_eq!(p[(150, 0)].a(), 0);
    }
}
