use eframe::egui::{self, Color32 as C};
use vay_engine::graphics::Sprite;
pub const LOGO: &[u8] = include_bytes!("../assets/vay.png");

pub struct Art {
    pub logo: Sprite,
    pub engraving: egui::TextureHandle,
}
impl Art {
    pub fn new(ctx: &egui::Context) -> Self {
        Self {
            engraving: ctx.load_texture(
                "VAY terminal engraving",
                crate::brand::pixels(),
                egui::TextureOptions::LINEAR,
            ),
            logo: Sprite::png(ctx, "VAY", LOGO).expect("embedded logo"),
        }
    }
}

// Bake lighting and a soft edge once, independent of the number of bodies.
pub fn disc(ctx: &egui::Context, name: &str, base: C, ring: bool) -> Sprite {
    let mut pixels = Vec::with_capacity(128 * 128);
    for y in 0..128 {
        for x in 0..128 {
            let p = (glam::Vec2::new(x as f32, y as f32) - 63.5) / 63.;
            let r = p.length();
            let light = (1. - 0.35 * p.y - 0.18 * p.x - 0.2 * r * r).clamp(0., 1.25);
            let shine = 130. * (-24. * (p + 0.32).length_squared()).exp();
            let shade = if ring && r < 0.69 { 0.34 } else { 1. };
            let channel = |v: u8| (v as f32 * light * shade + shine) as u8;
            pixels.push(C::from_rgba_unmultiplied(
                channel(base.r()),
                channel(base.g()),
                channel(base.b()),
                ((1. - r) * 63. * 255.) as u8,
            ));
        }
    }
    Sprite(ctx.load_texture(
        name,
        egui::ColorImage {
            size: [128, 128],
            pixels,
        },
        egui::TextureOptions::LINEAR,
    ))
}

// Twelve phases of a rotating copper arc around a shaded teal core.
pub fn orbit(ctx: &egui::Context) -> Sprite {
    const N: usize = 12;
    let size = [96 * N, 96];
    let mut pixels = Vec::with_capacity(size[0] * size[1]);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let p = (glam::Vec2::new((x % 96) as f32, y as f32) - 47.5) / 47.;
            let phase = (x / 96) as f32 * std::f32::consts::TAU / N as f32;
            let radius = p.length();
            let dot = p.dot(glam::Vec2::from_angle(phase));
            let color = if radius < 0.58 {
                super::MINT.gamma_multiply((0.6 + 0.55 * dot).clamp(0., 1.))
            } else if radius < 0.73 {
                super::INK
            } else if dot > 0.15 {
                super::GOLD
            } else {
                C::from_rgb(25, 120, 128)
            };
            pixels.push(color.gamma_multiply(((1. - radius) * 47.).clamp(0., 1.)));
        }
    }
    Sprite(ctx.load_texture(
        "Orbit",
        egui::ColorImage { size, pixels },
        egui::TextureOptions::LINEAR,
    ))
}
