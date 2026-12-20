//! Signal Run terrain. Grid positions are in the same units as the actors.
use super::*;
use serde::{Deserialize, Serialize};
use signal::{Actor, Role};
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub enum Tile {
    #[default]
    Floor,
    Wall,
    Trail,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Map {
    pub cells: [[Tile; 16]; 9],
    pub light: f32,
    #[serde(default)]
    pub textures: [String; 3],
    #[serde(default)]
    pub glow: f32,
}
impl Default for Map {
    fn default() -> Self {
        Self {
            cells: [[Tile::Floor; 16]; 9],
            light: 4.5,
            textures: Default::default(),
            glow: 0.,
        }
    }
}
impl Map {
    pub fn sample() -> Self {
        let mut map = Self::default();
        map.glow = 2.4;
        for (x, y) in [(2, 3), (2, 4), (5, 2), (8, 6), (11, 3), (14, 5)] {
            map.cells[y][x] = Tile::Wall;
        }
        for y in 1..4 {
            map.cells[y][1] = Tile::Trail;
        }
        map
    }
    pub fn blocked(&self, p: Vec2, r: f32) -> bool {
        for y in ((p.y - r).floor() as usize)..=((p.y + r).floor() as usize).min(8) {
            for x in ((p.x - r).floor() as usize)..=((p.x + r).floor() as usize).min(15) {
                if self.cells[y][x] == Tile::Wall {
                    let lo = Vec2::new(x as f32, y as f32);
                    if p.distance_squared(p.clamp(lo, lo + 1.)) < r * r {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn validate(&self, actors: &[Actor]) -> Result<(), String> {
        for path in &self.textures {
            if !path.is_empty()
                && (!path.to_ascii_lowercase().ends_with(".png")
                    || path.contains(['/', '\\', ':'])
                    || path.chars().any(char::is_control))
            {
                return Err("Invalid tile filename".into());
            }
        }
        if !(0.0..=5.).contains(&self.glow) || !(0.0..=9.).contains(&self.light) {
            return Err("Invalid light radius".into());
        }
        for a in actors {
            if a.behavior == Role::Decoration {
                continue;
            }
            if self.blocked(a.center(), a.radius) {
                return Err(format!("Wall overlaps {}", a.name));
            }
            if a.behavior == Role::Patrol {
                let extent = patrol_range(a);
                for (y, row) in self.cells.iter().enumerate() {
                    for (x, t) in row.iter().enumerate() {
                        if *t != Tile::Wall {
                            continue;
                        }
                        let p = a.center();
                        let dx = (p.x - (x as f32 + 0.5)).abs() - 0.5;
                        let dy = (p.y - (y as f32 + 0.5)).abs() - 0.5 - extent;
                        if Vec2::new(dx.max(0.), dy.max(0.)).length_squared() < a.radius * a.radius
                        {
                            return Err("Keep patrol paths clear".into());
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub fn slide(&self, from: Vec2, to: Vec2, r: f32) -> Vec2 {
        let mut next = from;
        for axis in 0..2 {
            let mut test = next;
            test[axis] = to[axis];
            if !self.blocked(test, r) {
                next = test;
            }
        }
        next
    }
    // Traverse grid boundaries from the light to a surface sample.
    fn visible(&self, start: Vec2, end: Vec2) -> bool {
        let d = end - start;
        let mut cell = start.floor();
        let goal = end.floor();
        let step = d.signum();
        let delta = Vec2::ONE / d.abs().max(Vec2::splat(1e-8));
        let mut next = ((cell + (step + 1.) * 0.5) - start).abs() * delta;
        if d.x == 0. {
            next.x = f32::INFINITY
        }
        if d.y == 0. {
            next.y = f32::INFINITY
        }
        for _ in 0..26 {
            if cell == goal {
                return true;
            }
            let axis = usize::from(next.y < next.x);
            cell[axis] += step[axis];
            next[axis] += delta[axis];
            if cell == goal {
                return true;
            }
            if self
                .cells
                .get(cell.y as usize)
                .and_then(|row| row.get(cell.x as usize))
                == Some(&Tile::Wall)
            {
                return false;
            }
        }
        false
    }
    pub fn draw(
        &self,
        paint: &egui::Painter,
        rect: egui::Rect,
        k: f32,
        actors: &[Actor],
        textures: &browser::Browser,
        editing: bool,
    ) {
        let screen = |p: Vec2| rect.min + egui::vec2(p.x, p.y) * k;
        for (y, row) in self.cells.iter().enumerate() {
            for (x, t) in row.iter().enumerate() {
                let origin = screen(Vec2::new(x as f32, y as f32));
                let cell = egui::Rect::from_min_size(origin, Size::splat(k));
                if editing {
                    paint.rect_stroke(
                        cell,
                        0.,
                        (1., C::from_rgb(39, 51, 71)),
                        egui::StrokeKind::Inside,
                    );
                }
                let key = &self.textures[match t {
                    Tile::Floor => 0,
                    Tile::Wall => 1,
                    Tile::Trail => 2,
                }];
                if let Some(strip) = textures.terrain(key) {
                    strip.draw(paint, if editing { cell.shrink(1.) } else { cell }, 0);
                    continue;
                }
                match t {
                    Tile::Wall => {
                        paint.rect_filled(cell.shrink(1.), 4., C::from_rgb(47, 63, 92));
                        paint.line_segment(
                            [origin + egui::vec2(4., 3.), origin + egui::vec2(k - 4., 3.)],
                            (2., C::from_rgb(105, 142, 175)),
                        );
                    }
                    Tile::Trail => {
                        paint.rect_filled(cell.shrink(2.), 3., C::from_rgb(12, 62, 66));
                    }
                    _ => {}
                }
            }
        }
        let pilot = actors
            .iter()
            .find(|a| a.behavior == Role::Pilot)
            .unwrap()
            .center();
        if self.light > 0. {
            self.light_mesh(paint, rect, k, pilot, self.light, MINT, true);
        }
        if self.glow > 0. {
            for a in actors
                .iter()
                .filter(|a| matches!(a.behavior, Role::Patrol | Role::Beacon))
                .take(12)
            {
                self.light_mesh(
                    paint,
                    rect,
                    k,
                    a.center(),
                    self.glow,
                    if a.behavior == Role::Beacon {
                        GOLD
                    } else {
                        C::from_rgb(255, 64, 96)
                    },
                    false,
                );
            }
        }
    }
    fn light_mesh(
        &self,
        paint: &egui::Painter,
        rect: egui::Rect,
        k: f32,
        pilot: Vec2,
        radius: f32,
        tint: C,
        shadow: bool,
    ) {
        let screen = |p: Vec2| rect.min + egui::vec2(p.x, p.y) * k;
        let mut mesh = egui::Mesh::default();
        const N: u32 = 6;
        let lo = ((pilot - radius).max(Vec2::ZERO) * N as f32)
            .floor()
            .as_uvec2();
        let hi = ((pilot + radius).min(SIZE) * N as f32).ceil().as_uvec2();
        let stride = hi.x - lo.x + 1;
        for y in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                let p = Vec2::new(x as f32, y as f32) / N as f32;
                let strength = (1. - pilot.distance(p) / radius).max(0.);
                let color = if strength == 0. {
                    C::TRANSPARENT
                } else if self.visible(pilot, p.min(SIZE - 0.001)) {
                    C::from_rgba_unmultiplied(
                        tint.r(),
                        tint.g(),
                        tint.b(),
                        (115. * strength * strength) as u8,
                    )
                } else if shadow {
                    C::from_black_alpha((145. * strength) as u8)
                } else {
                    C::TRANSPARENT
                };
                mesh.colored_vertex(screen(p), color);
                if x > lo.x && y > lo.y {
                    let i = (y - lo.y) * stride + x - lo.x;
                    mesh.add_triangle(i - stride - 1, i - stride, i);
                    mesh.add_triangle(i - stride - 1, i, i - 1);
                }
            }
        }
        paint.add(mesh);
    }
}
pub fn patrol_range(a: &Actor) -> f32 {
    let y = a.position[1];
    (y - a.radius).min(HEIGHT - y - a.radius).min(3.5)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shadow_and_slide() {
        let mut map = Map::default();
        map.cells[1][2] = Tile::Wall;
        let p = Vec2::new(1.7, 1.5);
        assert!(!map.visible(p, Vec2::new(4., 1.5)));
        assert!(map.visible(p, Vec2::new(1.7, 5.)));
        assert_eq!(map.slide(p, Vec2::new(1.85, 1.6), 0.2), Vec2::new(1.7, 1.6));
    }
    #[test]
    fn validate_patrol_path() {
        let mut map = Map::sample();
        let actors = signal::template();
        map.validate(&actors).unwrap();
        map.cells[2][4] = Tile::Wall;
        assert!(map.validate(&actors).is_err());
    }
}
