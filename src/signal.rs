use super::*;
use crate::tiles::{Map, Tile};
use serde::{Deserialize, Serialize};
use vay_engine::objects::Object;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Role {
    Pilot,
    Beacon,
    Patrol,
    Decoration,
}
pub type Actor = Object<Role>;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Ready,
    Running,
    Won,
    Lost,
}
pub struct Signal {
    pub actors: Vec<Actor>,
    live: Vec<Actor>,
    selected: usize,
    phase: Phase,
    time: f32,
    patrol_time: f32,
    pub rules: rules::Rules,
    edit: bool,
    paused: bool,
    history: Vec<(Vec<Actor>, Map)>,
    pub map: Map,
    pub(crate) textures: browser::Browser,
    brush: Option<Tile>,
    feedback: String,
}
pub fn template() -> Vec<Actor> {
    use Role::*;
    [
        (Pilot, 1.5, 4.5),
        (Beacon, 3., 1.5),
        (Beacon, 6., 7.4),
        (Beacon, 9., 2.),
        (Beacon, 12., 7.),
        (Beacon, 14.5, 3.),
        (Patrol, 4.5, 4.5),
        (Patrol, 7.5, 4.5),
        (Patrol, 10.5, 4.5),
        (Patrol, 13.25, 4.5),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (behavior, x, y))| Actor {
        name: format!("{behavior:?} {}", i + 1),
        position: [x, y],
        radius: if behavior == Patrol { 0.36 } else { 0.26 },
        behavior,
    })
    .collect()
}
pub fn validate(actors: &[Actor]) -> Result<(), String> {
    if actors.len() > 128
        || actors.iter().filter(|a| a.behavior == Role::Pilot).count() != 1
        || !actors.iter().any(|a| a.behavior == Role::Beacon)
    {
        return Err("Keep one pilot and at least one beacon (128 objects maximum).".into());
    }
    for (i, a) in actors.iter().enumerate() {
        if !a.valid(SIZE) || !(0.12..=0.75).contains(&a.radius) {
            return Err(format!(
                "Check the name, size and position of object {}.",
                i + 1
            ));
        }
        if a.behavior != Role::Decoration
            && actors[..i]
                .iter()
                .any(|b| b.behavior != Role::Decoration && a.touches(b))
        {
            return Err("Separate the starting positions.".into());
        }
    }
    Ok(())
}
impl Signal {
    pub fn new(actors: Vec<Actor>) -> Self {
        Self {
            live: actors.clone(),
            actors,
            selected: 0,
            phase: Phase::Ready,
            time: 0.,
            patrol_time: 0.,
            rules: Default::default(),
            edit: false,
            paused: false,
            history: vec![],
            map: Map::default(),
            textures: Default::default(),
            brush: None,
            feedback: String::new(),
        }
    }
    fn restart(&mut self) {
        self.phase = Phase::Ready;
        self.time = 0.;
        self.patrol_time = 0.;
        self.rules.restart();
        self.paused = false;
        self.live.clone_from(&self.actors);
    }
    fn change(&mut self, actors: Vec<Actor>, index: usize) {
        if let Err(e) = validate(&actors).and_then(|_| self.map.validate(&actors)) {
            self.feedback = e;
            return;
        }
        if self.history.len() >= 64 {
            self.history.remove(0);
        }
        self.history.push((
            std::mem::replace(&mut self.actors, actors),
            self.map.clone(),
        ));
        self.selected = index;
        self.feedback.clear();
        self.restart();
    }
    fn event(&mut self, name: &str, dt: f32) -> rules::Action {
        let p = self
            .live
            .iter()
            .find(|a| a.behavior == Role::Pilot)
            .unwrap()
            .center();
        let left = self
            .live
            .iter()
            .filter(|a| a.behavior == Role::Beacon)
            .count();
        self.rules.event(name, self.time, dt, p, left)
    }
    fn step(&mut self, input: Vec2, elapsed: f32) {
        if self.edit || self.paused {
            return;
        }
        if self.phase == Phase::Ready && input != Vec2::ZERO {
            self.event("start", 0.);
            self.phase = Phase::Running
        }
        if self.phase != Phase::Running {
            return;
        }
        let mut remaining = elapsed.clamp(0., 0.1);
        while remaining > 0. {
            let dt = remaining.min(DT);
            remaining -= dt;
            self.time += dt;
            let action = self.event("update", dt);
            self.patrol_time += dt * action.patrol;
            let mut pilot = None;
            for (a, start) in self.live.iter_mut().zip(&self.actors) {
                match a.behavior {
                    Role::Pilot => {
                        let pad = Vec2::splat(a.radius);
                        let to = (a.center() + input.normalize_or_zero() * dt * action.speed)
                            .clamp(pad, SIZE - pad);
                        a.position = self.map.slide(a.center(), to, a.radius).to_array();
                        pilot = Some(a.clone());
                    }
                    Role::Patrol => {
                        let y = start.position[1];
                        let extent = tiles::patrol_range(start);
                        a.position[1] =
                            y + extent * (self.patrol_time * (1.35 + a.position[0] * 0.055)).sin();
                    }
                    _ => {}
                }
            }
            let pilot = pilot.unwrap();
            if self
                .live
                .iter()
                .any(|a| a.behavior == Role::Patrol && pilot.touches(a))
            {
                self.event("loss", dt);
                self.phase = Phase::Lost;
                return;
            }
            let mut count = 0;
            for a in &mut self.live {
                if a.behavior == Role::Beacon && pilot.touches(a) {
                    a.behavior = Role::Decoration;
                    a.radius = 0.;
                    count += 1;
                }
            }
            for _ in 0..count {
                self.event("collect", dt);
            }
            if !self.live.iter().any(|a| a.behavior == Role::Beacon) {
                self.event("win", dt);
                self.phase = Phase::Won;
                return;
            }
        }
    }
    fn stamp(&mut self, at: Vec2, tile: Tile) {
        let (x, y) = (at.x.floor() as usize, at.y.floor() as usize);
        if x >= 16 || y >= 9 || self.map.cells[y][x] == tile {
            return;
        }
        let mut map = self.map.clone();
        map.cells[y][x] = tile;
        if let Err(e) = map.validate(&self.actors) {
            self.feedback = e;
            return;
        }
        if self.history.len() >= 64 {
            self.history.remove(0);
        }
        self.history
            .push((self.actors.clone(), std::mem::replace(&mut self.map, map)));
        self.feedback.clear();
    }
    fn hierarchy(&mut self, ui: &mut egui::Ui) {
        ui.colored_label(MINT, "TERRAIN");
        ui.horizontal_wrapped(|ui| {
            for (brush, label) in [
                (None, "Select"),
                (Some(Tile::Wall), "Wall"),
                (Some(Tile::Trail), "Trail"),
                (Some(Tile::Floor), "Erase"),
            ] {
                ui.selectable_value(&mut self.brush, brush, label);
            }
        });
        ui.add(egui::Slider::new(&mut self.map.light, 0.0..=9.).text("Light"));
        if self.brush.is_some() {
            ui.small("Click or drag to paint. Undo removes one tile.");
        }
        ui.separator();
        ui.add(egui::Slider::new(&mut self.map.glow, 0.0..=5.).text("Glows"));
        self.textures.terrain_panel(ui, &mut self.map.textures);
        ui.heading("Scene");
        ui.horizontal(|ui| {
            for role in [Role::Beacon, Role::Patrol, Role::Decoration] {
                if ui
                    .small_button(match role {
                        Role::Beacon => "+ Gold",
                        Role::Patrol => "+ Red",
                        _ => "+ Star",
                    })
                    .clicked()
                {
                    let mut next = self.actors.clone();
                    let i = next.len();
                    let mut actor = Actor {
                        name: format!("{role:?} {}", i + 1),
                        position: [1., 1.],
                        radius: 0.28,
                        behavior: role,
                    };
                    for n in 0..105 {
                        actor.position = [(n % 15 + 1) as f32, (n / 15 + 1) as f32];
                        if !next.iter().any(|a| a.touches(&actor))
                            && self.map.validate(std::slice::from_ref(&actor)).is_ok()
                        {
                            break;
                        }
                    }
                    next.push(actor);
                    self.change(next, i);
                }
            }
        });
        egui::ScrollArea::vertical()
            .max_height(150.)
            .id_salt("actors")
            .show(ui, |ui| {
                for role in [Role::Pilot, Role::Beacon, Role::Patrol, Role::Decoration] {
                    let count = self.actors.iter().filter(|a| a.behavior == role).count();
                    egui::CollapsingHeader::new(format!("{role:?}  ·  {count}"))
                        .id_salt(format!("{role:?}"))
                        .default_open(true)
                        .show(ui, |ui| {
                            for (i, a) in self
                                .actors
                                .iter()
                                .enumerate()
                                .filter(|(_, a)| a.behavior == role)
                            {
                                if ui.selectable_label(i == self.selected, &a.name).clicked() {
                                    self.selected = i;
                                    self.brush = None;
                                }
                            }
                        });
                }
            });
        ui.separator();
    }
    fn panel(&mut self, ui: &mut egui::Ui) {
        ui.colored_label(MINT, "INSPECTOR");
        let i = self.selected;
        let mut a = self.actors[i].clone();
        crate::components::Inspect::inspect(&mut a, ui);
        if self.brush.is_none() {
            ui.small("Click empty space to move.");
        }
        if a != self.actors[i] {
            let mut next = self.actors.clone();
            next[i] = a;
            self.change(next, i);
        }
        ui.horizontal(|ui| {
            if ui.button("Delete").clicked() {
                let mut next = self.actors.clone();
                next.remove(i);
                self.change(next, 0);
            }
            if ui
                .add_enabled(!self.history.is_empty(), egui::Button::new("Undo"))
                .clicked()
            {
                let (actors, map) = self.history.pop().unwrap();
                self.actors = actors;
                self.map.cells = map.cells;
                self.selected = 0;
                self.feedback.clear();
                self.restart();
            }
        });
        ui.colored_label(GOLD, &self.feedback);
    }
    pub fn show(&mut self, ctx: &egui::Context, player: bool, blocked: bool) {
        self.textures.ensure(ctx);
        if !player && self.rules.window(ctx) {
            self.restart();
        }
        let blocked = blocked || self.rules.editing();
        egui::TopBottomPanel::top("run").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(MINT, "SIGNAL RUN");
                self.rules.controls(ui, player);
                ui.label(format!(
                    "{} left   /   {:.1} s",
                    self.live
                        .iter()
                        .filter(|a| a.behavior == Role::Beacon)
                        .count(),
                    self.time
                ));
                if !player
                    && ui
                        .button(if self.edit { "Play" } else { "Edit level" })
                        .clicked()
                {
                    self.edit = !self.edit;
                    self.restart();
                }
                if ui.button("Restart").clicked() {
                    self.restart();
                }
                if !self.edit
                    && ui
                        .button(if self.paused { "Resume" } else { "Pause" })
                        .clicked()
                {
                    self.paused = !self.paused;
                }
                ui.weak("WASD or arrows   •   Collect gold, evade red");
            });
        });
        if self.edit {
            egui::SidePanel::left("signal hierarchy")
                .default_width(215.)
                .width_range(200.0..=320.)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.hierarchy(ui));
                });
            egui::SidePanel::right("actors")
                .default_width(214.)
                .width_range(200.0..=320.)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.panel(ui));
                });
        }
        if !blocked && !ctx.wants_keyboard_input() {
            let (v, dt, restart) = ctx.input(|i| {
                use egui::Key::*;
                let held = |x, y| {
                    if i.key_down(x) || i.key_down(y) {
                        1.
                    } else {
                        0.
                    }
                };
                (
                    Vec2::new(
                        held(D, ArrowRight) - held(A, ArrowLeft),
                        held(S, ArrowDown) - held(W, ArrowUp),
                    ),
                    i.unstable_dt,
                    i.key_pressed(R),
                )
            });
            if restart {
                self.restart()
            } else {
                self.step(v, dt)
            }
        }
        if self.phase == Phase::Running && !self.paused && !blocked {
            ctx.request_repaint();
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let k = (ui.available_width() / WIDTH).min(ui.available_height() / HEIGHT);
            if k <= 0. {
                return;
            }
            let rect =
                egui::Rect::from_center_size(ui.max_rect().center(), egui::vec2(WIDTH, HEIGHT) * k);
            let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());
            let paint = ui.painter_at(rect);
            paint.rect_filled(rect, 8., INK);
            if self.edit
                && !blocked
                && (response.clicked()
                    || (self.brush.is_some() && response.dragged_by(egui::PointerButton::Primary)))
            {
                if let Some(mouse) = response.interact_pointer_pos() {
                    let p = (mouse - rect.min) / k;
                    let at = Vec2::new(p.x, p.y);
                    if let Some(tile) = self.brush {
                        if rect.contains(mouse) {
                            self.stamp(at, tile);
                        }
                    } else if let Some(i) = self.actors.iter().rposition(|a| a.contains(at)) {
                        self.selected = i;
                    } else {
                        let mut next = self.actors.clone();
                        next[self.selected].position = at.to_array();
                        self.change(next, self.selected);
                    }
                }
            }
            let pos = |v: Vec2| rect.min + egui::vec2(v.x, v.y) * k;
            self.map
                .draw(&paint, rect, k, &self.live, &self.textures, self.edit);
            for n in 1..32 {
                for m in 1..18 {
                    paint.circle_filled(
                        pos(Vec2::new(n as f32, m as f32) * 0.5),
                        1.,
                        C::from_rgb(35, 52, 75),
                    );
                }
            }
            for (i, a) in self.live.iter().enumerate() {
                if a.radius == 0. {
                    continue;
                }
                let c = pos(a.center());
                let r = a.radius * k;
                let color = match a.behavior {
                    Role::Pilot => MINT,
                    Role::Beacon => GOLD,
                    Role::Patrol => C::from_rgb(255, 87, 105),
                    Role::Decoration => C::from_rgb(111, 134, 184),
                };
                paint.circle_filled(c, r * 1.65, color.gamma_multiply(0.12));
                match a.behavior {
                    Role::Pilot => {
                        paint.circle_filled(c, r, color);
                        paint.circle_filled(c, r * 0.52, INK);
                    }
                    Role::Beacon | Role::Decoration => {
                        paint.add(egui::Shape::convex_polygon(
                            vec![
                                c - egui::vec2(0., r),
                                c + egui::vec2(r, 0.),
                                c + egui::vec2(0., r),
                                c - egui::vec2(r, 0.),
                            ],
                            color,
                            egui::Stroke::NONE,
                        ));
                    }
                    Role::Patrol => {
                        paint.circle_filled(c, r, color);
                        for s in [-1., 1.] {
                            let d = egui::vec2(1., s) * r * 0.43;
                            paint.line_segment([c - d, c + d], (2., INK));
                        }
                    }
                }
                if self.edit && i == self.selected {
                    paint.circle_stroke(c, r + 5., (2., C::WHITE));
                }
            }
            if !self.edit {
                let text = if self.paused {
                    "Paused"
                } else {
                    match self.phase {
                        Phase::Ready => "Move to start",
                        Phase::Won => "All signals collected   /   R to replay",
                        Phase::Lost => "Signal lost   /   R to retry",
                        _ => "",
                    }
                };
                if !text.is_empty() {
                    paint.text(
                        rect.center_bottom() - egui::vec2(0., k * 0.45),
                        egui::Align2::CENTER_CENTER,
                        text,
                        egui::FontId::proportional((k * 0.36).clamp(12., 25.)),
                        C::WHITE,
                    );
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn win_then_restart() {
        let mut objects = template();
        objects.truncate(2);
        objects[1].position = [3., 4.5];
        let mut run = Signal::new(objects.clone());
        for _ in 0..5 {
            run.step(Vec2::X, 0.1);
        }
        assert_eq!(run.phase, Phase::Won);
        assert_eq!(objects, run.actors);
        run.restart();
        assert_eq!(run.live, objects);
        assert_eq!(run.phase, Phase::Ready);
    }
    #[test]
    fn patrol_collision_and_pause() {
        let mut objects = template();
        objects[6].position = [2.2, 4.5];
        let mut run = Signal::new(objects);
        run.paused = true;
        run.step(Vec2::X, 0.1);
        assert_eq!(run.time, 0.);
        run.paused = false;
        run.step(Vec2::X, 0.1);
        assert_eq!(run.phase, Phase::Lost);
    }
    #[test]
    fn malformed_levels() {
        let mut objects = template();
        assert!(validate(&objects).is_ok());
        objects[1].position = objects[0].position;
        assert!(validate(&objects).is_err());
        objects.remove(0);
        assert!(validate(&objects).is_err());
        let mut objects = template();
        objects.retain(|a| a.behavior != Role::Beacon);
        assert!(validate(&objects).is_err());
        let mut objects = template();
        objects[0].radius = f32::NAN;
        assert!(validate(&objects).is_err());
    }
    #[test]
    fn editor_draws_and_freezes_game() {
        let mut run = Signal::new(template());
        run.edit = true;
        let ctx = egui::Context::default();
        let out = ctx.run(Default::default(), |ctx| run.show(ctx, false, false));
        assert!(!out.shapes.is_empty());
        run.step(Vec2::Y, 0.1);
        assert_eq!(run.live, run.actors);
    }
}

#[cfg(test)]
mod terrain_tests {
    use super::*;
    #[test]
    fn sample_has_a_winning_route() {
        let mut run = Signal::new(template());
        run.map = Map::sample();
        for (x, y) in [
            (1.5, 0.29),
            (3., 0.29),
            (3., 1.5),
            (3., 0.29),
            (6.36, 0.29),
            (6.36, 7.4),
            (6.36, 0.29),
            (9., 0.29),
            (9., 2.),
            (9., 0.29),
            (12.36, 0.29),
            (12.36, 7.),
            (12.36, 0.29),
            (14.5, 0.29),
            (14.5, 3.),
        ] {
            for _ in 0..250 {
                let diff = Vec2::new(x, y) - run.live[0].center();
                if diff.length() < 0.02 || run.phase == Phase::Won {
                    break;
                }
                run.step(diff, DT);
                assert_ne!(run.phase, Phase::Lost);
            }
        }
        assert_eq!(run.phase, Phase::Won);
    }
    #[test]
    fn painting_respects_starts() {
        let mut run = Signal::new(template());
        run.stamp(Vec2::new(1.5, 4.5), Tile::Wall);
        assert!(run.history.is_empty());
        run.stamp(Vec2::new(2.5, 4.5), Tile::Wall);
        assert_eq!(run.history.len(), 1);
        for _ in 0..10 {
            run.step(Vec2::X, 0.1);
        }
        assert!(run.live[0].position[0] < 1.75);
    }
}

impl Signal {
    pub fn prefab(&self) -> Option<Actor> {
        let a = self.actors.get(self.selected)?;
        (self.edit && a.behavior != Role::Pilot).then(|| a.clone())
    }
    pub fn spawn_prefab(&mut self, mut actor: Actor) -> Result<(), String> {
        if actor.behavior == Role::Pilot {
            return Err("Only one pilot is allowed".into());
        }
        if self.actors.len() >= 128 {
            return Err("Maximum 128 actors".into());
        }
        if !actor.valid(SIZE) || !(0.12..=0.75).contains(&actor.radius) {
            return Err("Invalid actor prefab".into());
        }
        let mut next = self.actors.clone();
        let i = next.len();
        for n in 0..(31 * 17) {
            actor.position = [0.5 + (n % 31) as f32 * 0.5, 0.5 + (n / 31) as f32 * 0.5];
            if actor.valid(SIZE)
                && !self.actors.iter().any(|a| a.touches(&actor))
                && self.map.validate(std::slice::from_ref(&actor)).is_ok()
            {
                next.push(actor);
                self.change(next, i);
                self.edit = true;
                self.brush = None;
                return Ok(());
            }
        }
        Err("No free position for this actor".into())
    }
}
