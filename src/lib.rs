//! Fixed-step 2D world. Positions are measured from the top left, with +Y down.
pub mod graphics;
pub mod objects;
use glam::Vec2;
use hecs::World;
use rapier2d::prelude::*;
use serde::{Deserialize, Serialize};

pub const DT: f32 = 1.0 / 120.0;
pub const WIDTH: f32 = 16.;
pub const HEIGHT: f32 = 9.;
pub const PEG: f32 = 0.23;
pub const BALL: f32 = 0.18;

/// Position in board units, clockwise rotation in degrees and uniform scale.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(from = "SavedPeg")]
pub struct Peg {
    pub position: [f32; 2],
    pub degrees: f32,
    pub scale: f32,
    pub name: String,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum SavedPeg {
    Legacy([f32; 2]),
    Current {
        position: [f32; 2],
        degrees: f32,
        scale: f32,
        name: String,
    },
}
impl From<SavedPeg> for Peg {
    fn from(saved: SavedPeg) -> Self {
        match saved {
            SavedPeg::Legacy(p) => Self::new(p.into()),
            SavedPeg::Current {
                position,
                degrees,
                scale,
                name,
            } => Self {
                position,
                degrees,
                scale,
                name,
            },
        }
    }
}
impl Peg {
    pub fn new(p: Vec2) -> Self {
        Self {
            position: p.to_array(),
            degrees: 0.,
            scale: 1.,
            name: String::new(),
        }
    }
    pub fn center(&self) -> Vec2 {
        self.position.into()
    }
    pub fn radius(&self) -> f32 {
        self.scale * PEG
    }
    pub fn label(&self, i: usize) -> String {
        if self.name.trim().is_empty() {
            format!("Peg {:03}", i + 1)
        } else {
            self.name.clone()
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Scene {
    pub gravity: f32,
    pub bounce: f32,
    pub pegs: Vec<Peg>,
}
impl Scene {
    pub fn parse(data: &str) -> Result<Self, String> {
        let scene: Self = serde_json::from_str(data).map_err(|e| e.to_string())?;
        if !(1.0..=36.).contains(&scene.gravity)
            || !(0.0..=1.).contains(&scene.bounce)
            || scene.pegs.len() > 256
        {
            return Err("Invalid physics settings or too many pegs".into());
        }
        for (i, p) in scene.pegs.iter().enumerate() {
            scene
                .validate_peg(Some(i), p)
                .map_err(|e| format!("Peg {}: {e}", i + 1))?;
        }
        Ok(scene)
    }
    pub fn validate_peg(&self, replacing: Option<usize>, p: &Peg) -> Result<(), &'static str> {
        if replacing.is_some_and(|i| i >= self.pegs.len()) {
            return Err("Select an existing peg");
        }
        if replacing.is_none() && self.pegs.len() >= 256 {
            return Err("Maximum 256 pegs");
        }
        if p.name.chars().count() > 40 || p.name.chars().any(char::is_control) {
            return Err("Use a single line up to 40 characters");
        }
        if !(0.5..=2.).contains(&p.scale) || !(-360.0..=360.).contains(&p.degrees) {
            return Err("Invalid scale or angle");
        }
        if !(0.5..=15.5).contains(&p.position[0]) || !(1.25..=7.8).contains(&p.position[1]) {
            return Err("Outside the editable area");
        }
        if self.pegs.iter().enumerate().any(|(i, q)| {
            Some(i) != replacing && p.center().distance(q.center()) < p.radius() + q.radius() + 0.09
        }) {
            return Err("Too close to another peg");
        }
        Ok(())
    }
    pub fn pick(&self, at: Vec2) -> Option<usize> {
        self.pegs
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let d = at.distance(p.center());
                (d <= p.radius() + 0.12).then_some((i, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    }
    pub fn edit(&mut self, at: Vec2) -> bool {
        if let Some(i) = self.pick(at) {
            self.pegs.remove(i);
            return true;
        }
        let peg = Peg::new(at);
        if self.validate_peg(None, &peg).is_err() {
            return false;
        }
        self.pegs.push(peg);
        true
    }
}

#[derive(Clone, Copy)]
pub struct Disc {
    pub center: Vec2,
    pub radius: f32,
    pub radians: f32,
}
struct Body(RigidBodyHandle);
struct Lifetime(f32);
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Burst {
    pub count: u8,
    pub speed: f32,
    pub life: f32,
    pub spread: f32,
    pub size: f32,
    pub gravity: f32,
    pub color: [u8; 3],
}
impl Default for Burst {
    fn default() -> Self {
        Self {
            count: 16,
            speed: 5.,
            life: 0.45,
            spread: 156.,
            size: 0.08,
            gravity: 3.,
            color: [255, 188, 83],
        }
    }
}
impl Burst {
    pub fn valid(&self) -> bool {
        self.count <= 64
            && (0.5..=9.).contains(&self.speed)
            && (0.1..=2.).contains(&self.life)
            && (0.0..=180.).contains(&self.spread)
            && (0.02..=0.2).contains(&self.size)
            && (0.0..=20.).contains(&self.gravity)
    }
}
pub struct Spark {
    pub settings: Burst,
    pub position: Vec2,
    pub velocity: Vec2,
    pub remaining: f32,
}

#[derive(Default)]
pub struct Simulation {
    entities: World,
    bodies: RigidBodySet,
    colliders: ColliderSet,
    pipeline: PhysicsPipeline,
    islands: IslandManager,
    broad: BroadPhaseMultiSap,
    narrow: NarrowPhase,
    impulses: ImpulseJointSet,
    multibody: MultibodyJointSet,
    ccd: CCDSolver,
    pub sparks: Vec<Spark>,
    pub burst: Burst,
    pub gravity: f32,
    accumulator: f32,
}
impl Simulation {
    pub fn emit(&mut self, p: Vec2) {
        let b = self.burst;
        if !b.valid() {
            return;
        }
        for i in 0..b.count {
            if self.sparks.len() >= 4096 {
                break;
            }
            let t = if b.count == 1 {
                0.5
            } else {
                i as f32 / (b.count - 1) as f32
            };
            let angle = -std::f32::consts::FRAC_PI_2 + (t - 0.5) * b.spread.to_radians();
            self.sparks.push(Spark {
                position: p,
                velocity: Vec2::from_angle(angle) * b.speed * (0.4 + 0.2 * (i % 4) as f32),
                remaining: b.life,
                settings: b,
            });
        }
    }
    pub fn age_sparks(&mut self, dt: f32) {
        self.sparks.retain_mut(|s| {
            s.remaining -= dt;
            s.velocity.y += s.settings.gravity * dt;
            s.position += s.velocity * dt;
            s.remaining > 0.
        });
    }

    pub fn new(scene: &Scene) -> Self {
        let mut sim = Self {
            gravity: scene.gravity,
            ..Default::default()
        };
        for p in &scene.pegs {
            sim.entities.spawn((Disc {
                center: p.center(),
                radians: p.degrees.to_radians(),
                radius: p.radius(),
            },));
            sim.colliders.insert(
                ColliderBuilder::ball(p.radius())
                    .translation(vector![p.position[0], p.position[1]])
                    .restitution(scene.bounce)
                    .restitution_combine_rule(CoefficientCombineRule::Max),
            );
        }
        for x in [-0.5, WIDTH + 0.5] {
            sim.colliders.insert(
                ColliderBuilder::cuboid(0.5, HEIGHT)
                    .translation(vector![x, HEIGHT / 2.])
                    .restitution(0.65),
            );
        }
        sim
    }
    pub fn launch(&mut self, x: f32, vx: f32) -> bool {
        if self.active() >= 32 || !x.is_finite() || !vx.is_finite() {
            return false;
        }
        let center = Vec2::new(x.clamp(BALL, WIDTH - BALL), 0.35);
        let h = self.bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(vector![center.x, center.y])
                .linvel(vector![vx.clamp(-12., 12.), 0.])
                .ccd_enabled(true),
        );
        self.colliders
            .insert_with_parent(ColliderBuilder::ball(BALL), h, &mut self.bodies);
        self.entities.spawn((
            Disc {
                center,
                radius: BALL,
                radians: 0.,
            },
            Body(h),
            Lifetime(12.),
        ));
        true
    }
    pub fn active(&self) -> usize {
        self.bodies.len()
    }
    pub fn draw(&self, mut paint: impl FnMut(Disc, bool)) {
        for (_, (disc, body)) in self.entities.query::<(&Disc, Option<&Body>)>().iter() {
            paint(*disc, body.is_some())
        }
    }
    /// Return the x coordinates of balls crossing the finish line this frame.
    pub fn advance(&mut self, elapsed: f32) -> Vec<f32> {
        let mut exits = Vec::new();
        if !elapsed.is_finite() {
            return exits;
        }
        self.accumulator += elapsed.clamp(0., 0.1);
        while self.accumulator >= DT {
            self.accumulator -= DT;
            self.step(&mut exits);
        }
        exits
    }
    fn step(&mut self, exits: &mut Vec<f32>) {
        let params = IntegrationParameters {
            dt: DT,
            ..Default::default()
        };
        self.pipeline.step(
            &vector![0., self.gravity],
            &params,
            &mut self.islands,
            &mut self.broad,
            &mut self.narrow,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.impulses,
            &mut self.multibody,
            &mut self.ccd,
            None,
            &(),
            &(),
        );
        self.age_sparks(DT);
        let mut origins = Vec::new();
        let mut finished = Vec::new();
        for (id, (d, b, t)) in self
            .entities
            .query_mut::<(&mut Disc, &Body, &mut Lifetime)>()
        {
            let p = self.bodies[b.0].translation();
            d.center = Vec2::new(p.x, p.y);
            t.0 -= DT;
            if p.y >= HEIGHT - 0.3 {
                exits.push(p.x);
                origins.push(d.center);
            }
            if p.y >= HEIGHT - 0.3 || t.0 <= 0. {
                finished.push((id, b.0))
            }
        }
        for p in origins {
            self.emit(p);
        }
        for (id, h) in finished {
            self.entities.despawn(id).unwrap();
            self.bodies.remove(
                h,
                &mut self.islands,
                &mut self.colliders,
                &mut self.impulses,
                &mut self.multibody,
                true,
            );
        }
    }
}

#[test]
fn scaled_peg_uses_matching_physics_radius() {
    let mut scene = Scene::parse(include_str!("../assets/board.json")).unwrap();
    scene.pegs[0].scale = 1.8;
    let sim = Simulation::new(&scene);
    let peg = &scene.pegs[0];
    let collider = sim
        .colliders
        .iter()
        .map(|(_, c)| c)
        .find(|c| c.translation().x == peg.position[0] && c.translation().y == peg.position[1])
        .unwrap();
    assert_eq!(collider.shape().as_ball().unwrap().radius, peg.radius());
}
