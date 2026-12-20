use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Effects {
    pub burst: Burst,
    pub master: f32,
    pub launch: f32,
    pub score: f32,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            burst: Burst::default(),
            master: 0.8,
            launch: 0.75,
            score: 1.,
        }
    }
}
impl Effects {
    pub fn validate(&self) -> Result<(), String> {
        if !self.burst.valid()
            || ![self.master, self.launch, self.score]
                .iter()
                .all(|x| (0.0..=1.).contains(x))
        {
            return Err("Invalid particle or mixer setting".into());
        }
        Ok(())
    }
    pub fn gain(&self, scoring: bool) -> f32 {
        self.master * if scoring { self.score } else { self.launch }
    }
}
impl DropLab {
    pub fn effects_panel(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("Finish particles", |ui| {
            let b = &mut self.browser.style.effects.burst;
            ui.add(egui::Slider::new(&mut b.count, 0..=64).text("Count"));
            ui.add(egui::Slider::new(&mut b.life, 0.1..=2.).text("Life"));
            ui.add(egui::Slider::new(&mut b.speed, 0.5..=9.).text("Speed"));
            ui.add(egui::Slider::new(&mut b.spread, 0.0..=180.).text("Arc"));
            ui.add(egui::Slider::new(&mut b.gravity, 0.0..=20.).text("Gravity"));
            ui.add(egui::Slider::new(&mut b.size, 0.02..=0.2).text("Size"));
            ui.horizontal(|ui| {
                ui.color_edit_button_srgb(&mut b.color);
                if ui.button("Preview").clicked() {
                    self.sim.burst = *b;
                    self.sim.emit(Vec2::new(8., 8.6));
                    ui.ctx().request_repaint();
                }
                if ui.button("Reset").clicked() {
                    *b = Burst::default();
                }
            });
        });
        ui.collapsing("Audio mixer", |ui| {
            let e = &mut self.browser.style.effects;
            ui.add(egui::Slider::new(&mut e.master, 0.0..=1.).text("Master"));
            ui.add(egui::Slider::new(&mut e.launch, 0.0..=1.).text("Drop"));
            ui.add(egui::Slider::new(&mut e.score, 0.0..=1.).text("Score"));
            ui.horizontal(|ui| {
                if ui.button("Test drop").clicked() {
                    self.tone(330., false);
                }
                if ui.button("Test score").clicked() {
                    self.tone(890., true);
                }
            });
        });
    }
}
#[test]
fn mixer_channels() {
    let mut e = Effects::default();
    e.launch = 0.;
    assert_eq!(e.gain(false), 0.);
    assert!(e.gain(true) > 0.);
    e.master = 0.;
    assert_eq!(e.gain(true), 0.);
    e.burst.count = 65;
    assert!(e.validate().is_err());
}
