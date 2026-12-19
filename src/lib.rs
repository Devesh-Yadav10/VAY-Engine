//! Fixed-step 2D world. Positions are measured from the top left, with +Y down.
pub mod graphics;
use glam::Vec2;
use hecs::World;
use rapier2d::prelude::*;
use serde::{Deserialize, Serialize};

pub const DT: f32 = 1.0 / 120.0;
pub const WIDTH: f32 = 16.;
pub const HEIGHT: f32 = 9.;
pub const PEG: f32 = 0.23;
pub const BALL: f32 = 0.18;

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Scene {
    pub gravity: f32,
    pub bounce: f32,
    pub pegs: Vec<[f32; 2]>,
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
        for (i, &p) in scene.pegs.iter().enumerate() {
            if !scene.pegs[..i]
                .iter()
                .all(|&q| Vec2::from(q).distance(p.into()) >= 0.55)
                || !(0.5..=15.5).contains(&p[0])
                || !(1.25..=7.8).contains(&p[1])
            {
                return Err(format!("Invalid peg {}", i + 1));
            }
        }
        Ok(scene)
    }
    pub fn edit(&mut self, at: Vec2) -> bool {
        if let Some(i) = self.pegs.iter().position(|&p| at.distance(p.into()) < 0.45) {
            self.pegs.remove(i);
            return true;
        }
        if self.pegs.len() == 256
            || !(0.5..=15.5).contains(&at.x)
            || !(1.25..=7.8).contains(&at.y)
            || self.pegs.iter().any(|&p| at.distance(p.into()) < 0.55)
        {
            return false;
        }
        self.pegs.push(at.into());
        true
    }
}

#[derive(Clone, Copy)]
pub struct Disc {
    pub center: Vec2,
    pub radius: f32,
}
struct Body(RigidBodyHandle);
struct Lifetime(f32);
pub struct Spark {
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
    pub gravity: f32,
    accumulator: f32,
}
impl Simulation {
    pub fn new(scene: &Scene) -> Self {
        let mut sim = Self {
            gravity: scene.gravity,
            ..Default::default()
        };
        for &p in &scene.pegs {
            sim.entities.spawn((Disc {
                center: p.into(),
                radius: PEG,
            },));
            sim.colliders.insert(
                ColliderBuilder::ball(PEG)
                    .translation(vector![p[0], p[1]])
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
        self.sparks.retain_mut(|s| {
            s.remaining -= DT;
            s.position += s.velocity * DT;
            s.remaining > 0.
        });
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
                for i in 0..16 {
                    self.sparks.push(Spark {
                        position: d.center,
                        velocity: Vec2::from_angle(-0.2 - i as f32 * 0.18) * (2. + (i % 4) as f32),
                        remaining: 0.45,
                    })
                }
            }
            if p.y >= HEIGHT - 0.3 || t.0 <= 0. {
                finished.push((id, b.0))
            }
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
