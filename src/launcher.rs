use super::*;
use std::path::PathBuf;

impl DropLab {
    pub fn launcher(&mut self, ctx: &egui::Context) {
        let mut choice = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(INK).inner_margin(24.))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let art = self.art.get_or_insert_with(|| art::Art::new(ctx));
                        ui.image((art.logo.0.id(), Size::splat(80.)));
                        ui.vertical(|ui| {
                            ui.add_space(12.);
                            ui.colored_label(
                                MINT,
                                concat!("VAY ENGINE    /    ", env!("CARGO_PKG_VERSION")),
                            );
                            ui.heading("Start a project");
                        });
                    });
                    ui.add_space(14.);
                    let w = (ui.available_width() - 12.) * 0.5;
                    ui.horizontal(|ui| {
                        for (label, subtitle, color, signal) in [
                            ("Drop Lab", "Physics  ·  Sprites  ·  Particles", GOLD, false),
                            ("Signal Run", "Tilemaps  ·  Lighting  ·  Lua", MINT, true),
                        ] {
                            let (rect, res) =
                                ui.allocate_exact_size(Size::new(w, 140.), egui::Sense::click());
                            let paint = ui.painter_at(rect);
                            paint.rect_filled(
                                rect,
                                10.,
                                if res.hovered() {
                                    C::from_rgb(35, 52, 73)
                                } else {
                                    C::from_rgb(21, 33, 51)
                                },
                            );
                            for n in 0..7 {
                                let c = rect.min
                                    + egui::vec2(
                                        25. + n as f32 * 25.,
                                        28. + if n % 2 == 0 { 0. } else { 12. },
                                    );
                                if signal {
                                    paint.rect_filled(
                                        egui::Rect::from_center_size(c, Size::splat(13.)),
                                        2.,
                                        color,
                                    );
                                } else {
                                    paint.circle_stroke(c, 6., (3., color));
                                }
                            }
                            for (y, text, size, tint) in
                                [(66., label, 24., C::WHITE), (103., subtitle, 14., color)]
                            {
                                paint.text(
                                    rect.min + egui::vec2(18., y),
                                    egui::Align2::LEFT_TOP,
                                    text,
                                    egui::FontId::proportional(size),
                                    tint,
                                );
                            }
                            if res
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                choice = Some(if signal {
                                    project::Project::sample()
                                } else {
                                    project::Project::board()
                                });
                            }
                        }
                    });
                    ui.add_space(10.);
                    ui.horizontal(|ui| {
                        for (label, blank) in [
                            ("+   Blank 2D scene", true),
                            ("Copper Crossing   /   Platformer", false),
                        ] {
                            if ui
                                .add_sized(
                                    [w, 50.],
                                    egui::Button::new(
                                        egui::RichText::new(label).size(17.).color(if blank {
                                            MINT
                                        } else {
                                            GOLD
                                        }),
                                    ),
                                )
                                .clicked()
                            {
                                choice = Some(if blank {
                                    project::Project::blank()
                                } else {
                                    project::Project::copper()
                                });
                            }
                        }
                    });
                    ui.add_space(20.);
                    ui.horizontal(|ui| {
                        ui.heading("Saved projects");
                        if ui.button("Refresh").clicked() {
                            self.workspace.refresh();
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.workspace.filter)
                                .hint_text("Filter by name"),
                        );
                    });
                    ui.separator();
                    let mut open: Option<PathBuf> = None;
                    let filter = self.workspace.filter.to_lowercase();
                    let mut count = 0;
                    for path in &self.workspace.entries {
                        let name = path.file_stem().unwrap().to_string_lossy();
                        if !name.to_lowercase().contains(&filter) {
                            continue;
                        }
                        count += 1;
                        if ui
                            .selectable_label(false, egui::RichText::new(name.as_ref()).size(17.))
                            .clicked()
                        {
                            open = Some(path.clone());
                        }
                    }
                    if count == 0 {
                        ui.weak("No matching snapshots in projects/");
                    }
                    if let Some(p) = open {
                        match project::Project::read(&p) {
                            Ok(p) => choice = Some(p),
                            Err(e) => self.workspace.message = e,
                        }
                    }
                    ui.colored_label(GOLD, &self.workspace.message);
                });
            });
        if let Some(p) = choice {
            self.switch_project(p);
        }
    }
}
#[test]
fn launcher_renders_without_opening_a_game() {
    let ctx = egui::Context::default();
    let mut app = DropLab::with_audio(None);
    app.workspace.start = true;
    let out = ctx.run(Default::default(), |ctx| app.launcher(ctx));
    assert!(app.workspace.start);
    assert!(!out.shapes.is_empty());
    app.switch_project(project::Project::sample());
    assert!(!app.workspace.start);
}
