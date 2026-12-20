//! Editor controls shared by both templates. Callers own validation and undo.
use super::*;
use signal::{Actor, Role};
pub trait Inspect {
    fn transform(&mut self) -> (&mut String, &mut [f32; 2]);
    fn bounds(&self) -> (Vec2, Vec2);
    fn components(&mut self, ui: &mut egui::Ui);
    fn inspect(&mut self, ui: &mut egui::Ui) {
        let (min, max) = self.bounds();
        let (name, pos) = self.transform();
        ui.add(
            egui::TextEdit::singleline(name)
                .hint_text("Object name")
                .desired_width(180.)
                .char_limit(40),
        );
        egui::CollapsingHeader::new("Transform")
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (axis, prefix) in ["X ", "Y "].into_iter().enumerate() {
                        ui.add(
                            egui::DragValue::new(&mut pos[axis])
                                .speed(0.02)
                                .prefix(prefix)
                                .range(min[axis]..=max[axis]),
                        );
                    }
                });
            });
        self.components(ui);
    }
}
impl Inspect for Peg {
    fn transform(&mut self) -> (&mut String, &mut [f32; 2]) {
        (&mut self.name, &mut self.position)
    }
    fn bounds(&self) -> (Vec2, Vec2) {
        (Vec2::new(0.5, 1.25), Vec2::new(15.5, 7.8))
    }
    fn components(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new("Sprite and collider")
            .default_open(true)
            .show(ui, |ui| {
                ui.add(
                    egui::Slider::new(&mut self.degrees, -360.0..=360.)
                        .suffix("°")
                        .text("Angle"),
                );
                ui.add(egui::Slider::new(&mut self.scale, 0.5..=2.).text("Scale"));
                ui.small(format!("Collider radius  {:.3}", self.radius()));
            });
    }
}
impl Inspect for Actor {
    fn transform(&mut self) -> (&mut String, &mut [f32; 2]) {
        (&mut self.name, &mut self.position)
    }
    fn bounds(&self) -> (Vec2, Vec2) {
        let r = Vec2::splat(self.radius);
        (r, SIZE - r)
    }
    fn components(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new("Behavior and bounds")
            .default_open(true)
            .show(ui, |ui| {
                if self.behavior != Role::Pilot {
                    egui::ComboBox::from_label("Role")
                        .selected_text(format!("{:?}", self.behavior))
                        .show_ui(ui, |ui| {
                            for r in [Role::Beacon, Role::Patrol, Role::Decoration] {
                                ui.selectable_value(&mut self.behavior, r, format!("{r:?}"));
                            }
                        });
                } else {
                    ui.label("Pilot · player controlled");
                }
                ui.add(egui::Slider::new(&mut self.radius, 0.12..=0.75).text("Radius"));
            });
    }
}
