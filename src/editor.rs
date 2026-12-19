use super::*;

#[derive(Default)]
pub struct Editor {
    selection: Option<(usize, Peg)>,
    offset: Option<Vec2>,
    snap: bool,
    message: String,
}
impl Editor {
    pub fn pending(&self, scene: &Scene) -> bool {
        self.selection
            .as_ref()
            .is_some_and(|(i, p)| scene.pegs.get(*i) != Some(p))
    }
    pub fn grid(&self) -> i32 {
        if self.snap {
            4
        } else {
            2
        }
    }
    pub fn clear(&mut self) {
        self.selection = None;
        self.offset = None;
        self.message.clear();
    }
    fn select(&mut self, scene: &Scene, i: usize) {
        self.clear();
        self.selection = scene.pegs.get(i).cloned().map(|p| (i, p));
    }
    fn snapped(&self, p: Vec2) -> Vec2 {
        if self.snap {
            (p * 4.).round() / 4.
        } else {
            p
        }
    }
}
impl DropLab {
    fn commit_peg(&mut self, index: Option<usize>, peg: Peg) -> bool {
        if let Err(e) = self.scene.validate_peg(index, &peg) {
            self.editor.message = e.into();
            return false;
        }
        if index.is_some_and(|i| self.scene.pegs[i] == peg) {
            self.editor.message.clear();
            return false;
        }
        self.history.record(self.scene.pegs.clone());
        let i = match index {
            Some(i) => {
                self.scene.pegs[i] = peg;
                i
            }
            None => {
                self.scene.pegs.push(peg);
                self.scene.pegs.len() - 1
            }
        };
        self.editor.select(&self.scene, i);
        self.reset();
        true
    }
    fn delete_peg(&mut self) {
        if let Some((i, _)) = &self.editor.selection {
            self.history.record(self.scene.pegs.clone());
            self.scene.pegs.remove(*i);
            self.editor.clear();
            self.reset();
        }
    }
    fn duplicate(&mut self, mut p: Peg) {
        let origin = p.center();
        p.name = if p.name.is_empty() {
            String::new()
        } else {
            format!("{} copy", p.name.chars().take(35).collect::<String>())
        };
        for step in 1..=32 {
            for direction in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                p.position = self
                    .editor
                    .snapped(origin + direction * step as f32 * 0.5)
                    .to_array();
                if self.scene.validate_peg(None, &p).is_ok() {
                    self.commit_peg(None, p);
                    return;
                }
            }
        }
        self.editor.message = "No free spot on this row or column".into();
    }
    pub fn inspector(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.);
        ui.colored_label(MINT, "SCENE");
        ui.heading("Drop Lab");
        let selected = self.editor.selection.as_ref().map(|v| v.0);
        egui::CollapsingHeader::new(format!("Pegs  ·  {}", self.scene.pegs.len()))
            .default_open(true)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("pegs")
                    .max_height(154.)
                    .show(ui, |ui| {
                        for (i, p) in self.scene.pegs.iter().enumerate() {
                            if ui
                                .selectable_label(selected == Some(i), p.label(i))
                                .clicked()
                            {
                                self.editor.select(&self.scene, i);
                            }
                        }
                    });
            });
        ui.weak(format!("Runtime balls  ·  {}", self.sim.active()));
        ui.separator();
        ui.colored_label(MINT, "INSPECTOR");
        ui.checkbox(&mut self.editor.snap, "Snap to 0.25 units");
        if let Some((i, mut draft)) = self.editor.selection.clone() {
            ui.horizontal(|ui| {
                ui.strong(format!("Peg {:03}", i + 1));
                if ui.button("Focus").clicked() {
                    self.camera.center = self.scene.pegs[i].center();
                    self.camera.zoom = 2.;
                }
            });
            ui.add(
                egui::TextEdit::singleline(&mut draft.name)
                    .hint_text("Object name")
                    .char_limit(40)
                    .desired_width(184.),
            );
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut draft.position[0])
                        .speed(0.02)
                        .prefix("X ")
                        .range(0.5..=15.5),
                );
                ui.add(
                    egui::DragValue::new(&mut draft.position[1])
                        .speed(0.02)
                        .prefix("Y ")
                        .range(1.25..=7.8),
                );
            });
            ui.add(
                egui::Slider::new(&mut draft.degrees, -360.0..=360.)
                    .suffix("°")
                    .text("Angle"),
            );
            ui.add(egui::Slider::new(&mut draft.scale, 0.5..=2.).text("Scale"));
            ui.small(format!("Collider radius  {:.3}", draft.radius()));
            if draft != self.scene.pegs[i] {
                ui.colored_label(GOLD, "Unapplied changes");
            }
            self.editor.selection = Some((i, draft.clone()));
            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    draft.position = self.editor.snapped(draft.center()).to_array();
                    self.commit_peg(Some(i), draft.clone());
                }
                if ui.button("Revert").clicked() {
                    self.editor.select(&self.scene, i);
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Duplicate").clicked() {
                    self.duplicate(draft);
                }
                if ui.button("Delete").clicked() {
                    self.delete_peg();
                }
            });
        } else {
            ui.label("Select a peg on the board or in the scene list.");
        }
        if !self.editor.message.is_empty() {
            ui.colored_label(GOLD, &self.editor.message);
        }
    }
    pub fn handle_board(&mut self, response: &egui::Response, rect: egui::Rect, scale: f32) {
        let primary = egui::PointerButton::Primary;
        let camera = self.camera;
        let world = |p| camera.world(p, rect.center(), scale);
        if response.clicked_by(primary) {
            if let Some(mouse) = response.interact_pointer_pos() {
                let p = world(mouse);
                if let Some(i) = self.scene.pick(p) {
                    self.editor.select(&self.scene, i);
                } else {
                    self.commit_peg(None, Peg::new(self.editor.snapped(p)));
                }
            }
        }
        if response.drag_started_by(primary) {
            if let Some(origin) = response.ctx.input(|i| i.pointer.press_origin()).map(world) {
                if let Some(i) = self.scene.pick(origin) {
                    self.editor.select(&self.scene, i);
                    self.editor.offset = Some(self.scene.pegs[i].center() - origin);
                }
            }
        }
        if let Some(offset) = self.editor.offset {
            if let Some(mouse) = response.ctx.input(|i| i.pointer.latest_pos()) {
                let at = self.editor.snapped(world(mouse) + offset);
                if let Some((_, p)) = &mut self.editor.selection {
                    p.position = at.to_array();
                }
            }
            if response.drag_stopped_by(primary) {
                self.editor.offset = None;
                if let Some((i, p)) = self.editor.selection.clone() {
                    if !self.commit_peg(Some(i), p) {
                        self.editor.selection = Some((i, self.scene.pegs[i].clone()));
                    }
                }
            } else if !response.ctx.input(|i| i.pointer.primary_down()) {
                self.editor.clear();
            }
        }
    }
    pub fn overlay(&self, paint: &egui::Painter, rect: egui::Rect, scale: f32) {
        if let Some((i, p)) = &self.editor.selection {
            let c = self.camera.screen(p.center(), rect.center(), scale);
            let r = p.radius() * scale * self.camera.zoom;
            let color = if self.scene.validate_peg(Some(*i), p).is_ok() {
                GOLD
            } else {
                C::LIGHT_RED
            };
            let end = c + egui::Vec2::angled(p.degrees.to_radians()) * (r + 9.);
            paint.circle_stroke(c, r + 4., (2., color));
            paint.line_segment([c, end], (2., color));
            paint.circle_filled(end, 3., color);
            paint.text(
                c - egui::vec2(0., r + 9.),
                egui::Align2::CENTER_BOTTOM,
                p.label(*i),
                egui::FontId::monospace(12.),
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2};

    fn frame(app: &mut DropLab, ctx: &egui::Context, events: Vec<Event>) {
        let _ = ctx.run(
            egui::RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, Size::new(800., 450.))),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| app.board(ui));
            },
        );
    }
    fn drag(app: &mut DropLab, to: Pos2) {
        let ctx = egui::Context::default();
        let start = egui::pos2(200., 100.);
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(app, &ctx, vec![]);
        frame(
            app,
            &ctx,
            vec![Event::PointerMoved(start), button(start, true)],
        );
        frame(app, &ctx, vec![Event::PointerMoved(egui::pos2(225., 110.))]);
        frame(app, &ctx, vec![Event::PointerMoved(to)]);
        frame(app, &ctx, vec![button(to, false)]);
    }
    #[test]
    fn drag_snaps_and_records_once() {
        let mut app = DropLab::with_audio(None);
        app.edit = true;
        app.editor.snap = true;
        let before = app.scene.clone();
        drag(&mut app, egui::pos2(273., 126.));
        assert_eq!(app.scene.pegs[0].position, [5.5, 2.5]);
        app.history.undo(&mut app.scene.pegs);
        assert_eq!(app.scene, before);
        assert!(!app.history.can_undo());
    }
    #[test]
    fn occupied_drop_leaves_layout_and_history_intact() {
        let mut app = DropLab::with_audio(None);
        app.edit = true;
        let before = app.scene.clone();
        drag(&mut app, egui::pos2(400., 100.));
        assert_eq!(app.scene, before);
        assert!(!app.history.can_undo());
        assert!(!app.editor.message.is_empty());
    }
    #[test]
    fn edit_round_trip_and_simulation() {
        let mut app = DropLab::with_audio(None);
        let mut p = app.scene.pegs[0].clone();
        p.name = "North".into();
        p.scale = 1.6;
        p.degrees = 90.;
        assert!(app.commit_peg(Some(0), p.clone()));
        assert_eq!(Scene::parse(&app.json()).unwrap().pegs[0], p);
        let mut found = false;
        app.sim.draw(|d, mobile| {
            if !mobile && d.center == p.center() {
                found = true;
                assert_eq!(d.radius, p.radius());
                assert_eq!(d.radians, std::f32::consts::FRAC_PI_2);
            }
        });
        assert!(found);
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::SidePanel::right("scene").show(ctx, |ui| app.inspector(ui));
        });
        assert_eq!(app.scene.pegs[0], p);
    }
    #[test]
    fn duplicate_delete_and_restore() {
        let mut app = DropLab::with_audio(None);
        let before = app.scene.clone();
        app.duplicate(app.scene.pegs[0].clone());
        let copied = app.scene.clone();
        assert_eq!(copied.pegs.len(), before.pegs.len() + 1);
        assert!(Scene::parse(&app.json()).is_ok());
        app.delete_peg();
        assert_eq!(app.scene, before);
        assert!(app.editor.selection.is_none());
        app.history.undo(&mut app.scene.pegs);
        assert_eq!(app.scene, copied);
    }
    #[test]
    fn scale_and_bounds_are_validated_before_changes() {
        let mut app = DropLab::with_audio(None);
        let mut p = Peg::new(Vec2::new(4.6, 2.));
        assert!(app.scene.validate_peg(None, &p).is_ok());
        p.scale = 2.;
        assert!(!app.commit_peg(None, p.clone()));
        p.position = [-1., 3.];
        assert!(!app.commit_peg(None, p.clone()));
        p.position = [7., 4.];
        p.scale = f32::NAN;
        assert!(!app.commit_peg(None, p));
        assert!(!app.history.can_undo());
    }
}
