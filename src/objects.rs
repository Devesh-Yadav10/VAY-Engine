//! Serializable 2D objects. Games supply their own behavior type.
use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Object<T> {
    pub name: String,
    pub position: [f32; 2],
    pub radius: f32,
    pub behavior: T,
}
impl<T> Object<T> {
    pub fn center(&self) -> Vec2 {
        self.position.into()
    }
    pub fn contains(&self, point: Vec2) -> bool {
        self.center().distance_squared(point) <= self.radius * self.radius
    }
    pub fn touches<U>(&self, other: &Object<U>) -> bool {
        self.center().distance_squared(other.center()) <= (self.radius + other.radius).powi(2)
    }
    pub fn valid(&self, bounds: Vec2) -> bool {
        let p = self.center();
        !self.name.trim().is_empty()
            && self.name.chars().count() <= 40
            && !self.name.chars().any(char::is_control)
            && self.radius.is_finite()
            && self.radius > 0.
            && p.cmpge(Vec2::splat(self.radius)).all()
            && p.cmple(bounds - self.radius).all()
    }
}
