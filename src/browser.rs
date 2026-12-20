use super::art;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::Path;
use vay_engine::graphics::{frame_count, AnimationClock, Sprite, Strip};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Style {
    pub ball: String,
    pub peg: String,
    pub fps: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curve: Vec<f32>,
    #[serde(default)]
    pub effects: crate::effects::Effects,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            ball: "Orbit".into(),
            peg: "Jade".into(),
            fps: 12,
            curve: vec![],
            effects: Default::default(),
        }
    }
}
impl Style {
    pub fn load(data: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct File {
            #[serde(default)]
            style: Style,
        }
        let mut s = serde_json::from_str::<File>(data)
            .map_err(|e| e.to_string())?
            .style;
        s.fps = s.fps.clamp(1, 30);
        crate::launch::validate(&s.curve)?;
        s.effects.validate()?;
        Ok(s)
    }
}
#[derive(Default)]
pub struct Browser {
    pub open: bool,
    pub style: Style,
    pub clock: AnimationClock,
    items: Vec<(String, Strip)>,
    selected: usize,
    stopped: bool,
    notice: String,
}
pub(crate) fn png(bytes: &[u8], ctx: &egui::Context, name: &str) -> Result<Strip, String> {
    if bytes.len() < 24 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || &bytes[12..16] != b"IHDR" {
        return Err("Invalid PNG header".into());
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap()) as usize;
    let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap()) as usize;
    if w > 2048 || h > 512 {
        return Err("Maximum size 2048 × 512".into());
    }
    frame_count(w, h)?;
    Strip::new(Sprite::png(ctx, name, bytes)?)
}
impl Browser {
    pub fn stopped_reset(&mut self) {
        self.stopped = false;
        self.clock.seek(0);
    }
    pub fn from_board(data: &str) -> Self {
        Self {
            style: Style::load(data).expect("embedded style"),
            ..Default::default()
        }
    }
    pub fn refresh(&mut self, ctx: &egui::Context, dir: &Path) {
        self.selected = 0;
        self.items = vec![
            ("Orbit".into(), Strip::new(art::orbit(ctx)).unwrap()),
            (
                "Jade".into(),
                Strip::new(art::disc(ctx, "peg", super::MINT, true)).unwrap(),
            ),
            (
                "Amber".into(),
                Strip::new(art::disc(ctx, "ball", super::GOLD, false)).unwrap(),
            ),
        ];
        self.notice.clear();
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(e) => {
                self.notice = e.to_string();
                return;
            }
        };
        let mut paths: Vec<_> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
            .collect();
        paths.sort();
        if paths.len() > 32 {
            self.notice = "Showing first 32 PNG files. ".into();
        }
        for path in paths.into_iter().take(32) {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let result = path.metadata().map_err(|e| e.to_string()).and_then(|m| {
                if m.len() > 4 * 1024 * 1024 {
                    return Err("Exceeds 4 MiB".into());
                }
                png(
                    &std::fs::read(&path).map_err(|e| e.to_string())?,
                    ctx,
                    &name,
                )
            });
            match result {
                Ok(strip) => self.items.push((name, strip)),
                Err(e) => self.notice.push_str(&format!("{name}: {e}\n")),
            }
        }
    }
    pub fn ensure(&mut self, ctx: &egui::Context) {
        if self.items.is_empty() {
            self.refresh(ctx, Path::new("sprites"));
        }
    }
    pub fn strip(&self, mobile: bool) -> &Strip {
        let name = if mobile {
            &self.style.ball
        } else {
            &self.style.peg
        };
        &self
            .items
            .iter()
            .find(|(n, _)| n == name)
            .unwrap_or(&self.items[if mobile { 2 } else { 1 }])
            .1
    }
    pub fn tick(&mut self, ctx: &egui::Context, playing: bool, active: bool) {
        self.ensure(ctx);
        let preview = self.open && self.items[self.selected].1.frames() > 1;
        let animated = self.strip(false).frames() > 1 || (active && self.strip(true).frames() > 1);
        if !self.stopped && ((playing && animated) || preview) {
            self.clock
                .advance(ctx.input(|i| i.unstable_dt) as f64, self.style.fps);
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                1. / self.style.fps as f64,
            ));
        }
    }
    pub fn window(&mut self, ctx: &egui::Context) {
        let mut open = self.open;
        egui::Window::new("Sprite browser")
            .open(&mut open)
            .resizable(false)
            .default_width(320.)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Sprites");
                    if ui.button("Refresh").clicked() {
                        self.refresh(ctx, Path::new("sprites"));
                    }
                });
                ui.small("Add PNGs to sprites/ and refresh. Use square frames in one row.");
                egui::ScrollArea::vertical()
                    .id_salt("sprite_list")
                    .max_height(148.)
                    .show(ui, |ui| {
                        for (i, (name, s)) in self.items.iter().enumerate() {
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(
                                    egui::Vec2::splat(30.),
                                    egui::Sense::click(),
                                );
                                s.draw(ui.painter(), r, 0);
                                if ui.selectable_label(i == self.selected, name).clicked() {
                                    self.selected = i;
                                    self.clock.seek(0);
                                }
                                ui.weak(format!("{} frames", s.frames()));
                            });
                        }
                    });
                ui.separator();
                let (name, s) = &self.items[self.selected];
                ui.horizontal(|ui| {
                    let (r, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(94.), egui::Sense::click());
                    s.draw(ui.painter(), r, self.clock.frame());
                    ui.vertical(|ui| {
                        ui.strong(name);
                        if ui.button("Use for balls").clicked() {
                            self.style.ball = name.clone();
                        }
                        if ui.button("Use for pegs").clicked() {
                            self.style.peg = name.clone();
                        }
                    });
                });
                ui.add(egui::Slider::new(&mut self.style.fps, 1..=30).text("FPS"));
                ui.horizontal(|ui| {
                    if ui
                        .button(if self.stopped {
                            "Play"
                        } else {
                            "Pause animation"
                        })
                        .clicked()
                    {
                        self.stopped = !self.stopped;
                    }
                    if ui.button("Step").clicked() {
                        self.stopped = true;
                        self.clock.seek(self.clock.frame().wrapping_add(1));
                    }
                    ui.label(format!(
                        "{} / {}",
                        1 + self.clock.frame() % s.frames(),
                        s.frames()
                    ));
                });
                for (role, n) in [("Ball", &self.style.ball), ("Peg", &self.style.peg)] {
                    if self.items.iter().any(|(k, _)| k == n) {
                        ui.label(format!("{role} · {n}"));
                    } else {
                        ui.colored_label(
                            super::GOLD,
                            format!("{role} · {n} missing, using default"),
                        );
                    }
                }
                if !self.notice.is_empty() {
                    ui.colored_label(super::GOLD, &self.notice);
                }
            });
        self.open = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_validation() {
        let ctx = egui::Context::default();
        assert_eq!(png(art::LOGO, &ctx, "logo").unwrap().frames(), 1);
        assert!(png(&art::LOGO[..20], &ctx, "short").is_err());
        let mut header = art::LOGO[..24].to_vec();
        header[16..20].copy_from_slice(&4096u32.to_be_bytes());
        assert!(png(&header, &ctx, "wide").is_err());
    }
    #[test]
    fn legacy_and_new_saves() {
        assert_eq!(Style::load(super::super::BOARD).unwrap(), Style::default());
        let mut app = super::super::DropLab::with_audio(None);
        app.browser.style.ball = "flame.png".into();
        app.browser.style.fps = 17;
        assert_eq!(Style::load(&app.json()).unwrap(), app.browser.style);
        assert_eq!(vay_engine::Scene::parse(&app.json()).unwrap(), app.scene);
    }
    #[test]
    fn refresh_handles_missing_and_broken_assets() {
        let ctx = egui::Context::default();
        let dir = std::env::temp_dir().join(format!("vay-sprites-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("good.png"), art::LOGO).unwrap();
        std::fs::write(dir.join("bad.png"), b"bad").unwrap();
        let mut b = Browser::default();
        b.refresh(&ctx, &dir);
        assert_eq!(b.items.len(), 4);
        assert!(b.notice.contains("bad.png"));
        b.style.ball = "good.png".into();
        assert_eq!(b.strip(true).sprite.0.size(), [256, 256]);
        std::fs::remove_dir_all(&dir).unwrap();
        b.refresh(&ctx, &dir);
        assert_eq!(b.strip(true).sprite.0.size(), [128, 128]);
        assert_eq!(b.style.ball, "good.png");
    }
    #[test]
    fn preview_window_and_pause() {
        let ctx = egui::Context::default();
        let mut browser = Browser {
            open: true,
            ..Default::default()
        };
        let _ = ctx.run(Default::default(), |ctx| {
            browser.tick(ctx, true, true);
            browser.window(ctx);
            browser.stopped = true;
            browser.clock.seek(9);
            browser.tick(ctx, true, true);
            assert_eq!(browser.clock.frame(), 9);
            assert_eq!(browser.strip(true).frames(), 12);
        });
    }
}
