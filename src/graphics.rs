//! Shared 2D camera and sprite resources for egui viewports.
use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle};
use glam::Vec2;

#[derive(Clone, Copy)]
pub struct Camera {
    pub zoom: f32,
    pub center: Vec2,
}
impl Camera {
    pub fn fit(size: Vec2) -> Self {
        Self {
            zoom: 1.,
            center: size * 0.5,
        }
    }
    pub fn constrain(&mut self, size: Vec2) {
        self.zoom = self.zoom.clamp(1., 4.);
        let half = size * (0.5 / self.zoom);
        self.center = self.center.clamp(half, size - half);
    }
    pub fn screen(&self, world: Vec2, origin: Pos2, scale: f32) -> Pos2 {
        let delta = (world - self.center) * scale * self.zoom;
        origin + egui::vec2(delta.x, delta.y)
    }
    pub fn world(&self, screen: Pos2, origin: Pos2, scale: f32) -> Vec2 {
        let delta = screen - origin;
        self.center + Vec2::new(delta.x, delta.y) / (scale * self.zoom)
    }
}

/// The texture is uploaded once and released after its last handle is dropped.
pub struct Sprite(pub TextureHandle);
impl Sprite {
    pub fn png(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Result<Self, String> {
        let icon = eframe::icon_data::from_png_bytes(bytes).map_err(|e| e.to_string())?;
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [icon.width as usize, icon.height as usize],
            &icon.rgba,
        );
        Ok(Self(ctx.load_texture(
            name,
            image,
            egui::TextureOptions::LINEAR,
        )))
    }
    pub fn draw(&self, paint: &egui::Painter, rect: Rect, tint: Color32) {
        paint.image(
            self.0.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
            tint,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_round_trip() {
        let mut cam = Camera::fit(Vec2::new(16., 9.));
        cam.zoom = 2.5;
        cam.center = Vec2::new(10., 6.);
        let p = Vec2::new(9.8, 5.7);
        let origin = egui::pos2(570., 380.);
        assert!(
            cam.world(cam.screen(p, origin, 47.), origin, 47.)
                .distance(p)
                < 0.0001
        );
    }
    #[test]
    fn camera_stays_inside() {
        let size = Vec2::new(16., 9.);
        let mut cam = Camera {
            zoom: 7.,
            center: Vec2::new(-10., 20.),
        };
        cam.constrain(size);
        assert_eq!(cam.center, Vec2::new(2., 7.875));
        cam.zoom = 1.;
        cam.constrain(size);
        assert_eq!(cam.center, size * 0.5);
    }
    #[test]
    fn rejects_corrupt_texture() {
        assert!(Sprite::png(&egui::Context::default(), "bad", b"invalid").is_err());
    }
}
