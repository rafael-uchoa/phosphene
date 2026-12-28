//! The one who sings: the way it swims, and what it looks like when it is made of stars.
use super::*;
use crate::gfx::{Band, Mote};
use glam::{Mat3, Vec4};

/// A smooth way through points: where one is after `u` of them, and which way it goes there.
pub fn course(p: impl Fn(usize) -> Vec3, u: f32) -> (Vec3, Vec3) {
    let u = u.max(0.0) + 1.0;
    let (k, f) = (u as usize, u.fract());
    let (a, b, c, d) = (p(k - 1), p(k), p(k + 1), p(k + 2));
    let at = 0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f);
    let go = 0.5 * ((c - a) + 2.0 * (2.0 * a - 5.0 * b + 4.0 * c - d) * f + 3.0 * (3.0 * b - a - 3.0 * c + d) * f * f);
    (at, go)
}
/// The head goes ahead, and it leans into its curves. `next`: where it will be heading in a moment
pub fn heading(go: Vec3, next: Vec3) -> Quat {
    let z = go.normalize_or(Vec3::X);
    let bank = z.cross(next.normalize_or(Vec3::X)).y;
    let up = Vec3::Y * (1.0 - z.y.max(0.0)) + Vec3::Z * z.y.max(0.0);
    let x = up.cross(z).normalize_or(Vec3::Z);
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) * Quat::from_rotation_z(-bank * 1.6)
}
/// Its body as lines, like a constellation. The same shape as in `reef.hlsl`: the head at +17, the tail at -19.
pub struct Stars {
    lines: Vec<Vec<Vec3>>,
}
impl Stars {
    /// `t`: for the wave that runs through it
    pub fn new(t: f32) -> Stars {
        let bow = |z: f32| (z * 0.16 + t * 0.85).sin() * (0.05 + 0.95 * ((4.0 - z) / 20.0).clamp(0.0, 1.0).powi(2)) * 1.7;
        let thick = |x: f32| if x > 5.0 { 3.6 * (1.0 - ((x - 5.0) / 13.5).powi(2)).clamp(0.0, 1.0).powf(0.58) } else { mix(0.40, 3.6, ease((x + 19.0) / 25.0)) };
        let mut lines: Vec<Vec<Vec3>> = vec![];
        for k in 0..8 {
            let (s, c) = (k as f32 * std::f32::consts::TAU / 8.0).sin_cos();
            let l = (0..=20).map(|i| {
                let x = mix(-18.5, 18.3, i as f32 / 20.0);
                let r = thick(x);
                let up = if c > 0.0 { r / mix(1.05, 1.42, ease_in(2.0, 14.0, x)) } else { r / 0.92 };
                Vec3::new(s * r / mix(1.55, 1.0, ease_in(-18.0, -6.0, x)), c * up - 0.35 * ease_in(3.0, 15.0, x) + bow(x), x)
            });
            lines.push(l.collect());
        }
        let beat = 0.35 * (t * 0.7).sin() - 0.35;
        for side in [-1.0, 1.0] {
            // the long ones at its sides: once around the edge
            let fin = |x: f32, e: f32| {
                let w = mix(1.45, 0.30, (x / 9.5).clamp(0.0, 1.0).powi(2));
                let p = Quat::from_rotation_y(0.55) * Vec3::new(x, 0.0, -0.030 * x * x + e * w);
                let p = Quat::from_rotation_z(beat) * p + Vec3::new(2.6, -1.0, 7.0);
                Vec3::new(p.x * side, p.y + bow(p.z), p.z)
            };
            lines.push((0..=7).map(|i| fin(9.5 * i as f32 / 7.0, 1.0)).chain((0..=7).rev().map(|i| fin(9.5 * i as f32 / 7.0, -1.0))).collect());
            let fluke = |x: f32, e: f32| {
                let w = mix(1.45, 0.10, (x / 5.8).clamp(0.0, 1.0).powf(1.6));
                let z = -17.9 - 0.42 * x + 0.030 * x * x + e * w;
                Vec3::new(x * side, 0.03 * x * x + bow(z), z)
            };
            lines.push((0..=5).map(|i| fluke(5.8 * i as f32 / 5.0, 1.0)).chain((0..=5).rev().map(|i| fluke(5.8 * i as f32 / 5.0, -1.0))).collect());
            // its smile, and its eye
            lines.push((0..=6).map(|i| {
                let x = mix(8.0, 17.4, i as f32 / 6.0);
                Vec3::new(side * thick(x) * 0.95, -0.95 + 0.09 * (x - 8.0) + 0.022 * (x - 11.0).powi(2) + bow(x), x)
            }).collect());
        }
        Stars { lines }
    }
    pub fn bands(&self, at: Vec3, turn: Quat, size: f32, bright: f32, way: &mut Vec<Vec4>, bands: &mut Vec<Band>) {
        for (k, l) in self.lines.iter().enumerate() {
            let first = way.len() as u32;
            way.extend(l.iter().map(|p| (at + turn * (*p * size)).extend(1.0)));
            let n = l.len() as u32;
            bands.push(Band { first, n, width: 0.10 * size, bright: bright * if k < 8 { 0.55 } else { 0.9 }, hue: 0.58 + 0.02 * k as f32, turn: 0.012, fine: 4, ..Default::default() });
        }
    }
    pub fn motes(&self, at: Vec3, turn: Quat, size: f32, bright: f32, t: f32, out: &mut Vec<Mote>) {
        for (k, l) in self.lines.iter().enumerate() {
            for (i, p) in l.iter().enumerate().filter(|(i, _)| (i + k) % 2 == 0) {
                let mut d = Dice((k * 57 + i * 13 + 5) as u32);
                let (a, b) = (d.roll(), d.roll());
                let twinkle = 0.55 + 0.45 * (t * (1.0 + 2.0 * a) + b * 20.0).sin();
                let c = Vec3::new(0.75 + 0.35 * a, 0.92, 1.15 + 0.3 * b) * bright * twinkle;
                out.push(Mote { at: at + turn * (*p * size), size: (0.45 + 0.75 * b * b) * size, col: c, kind: 1.0, ..Default::default() });
            }
        }
        for side in [-1.0, 1.0] {
            out.push(Mote { at: at + turn * (Vec3::new(2.65 * side, -0.5, 8.6) * size), size: 0.9 * size, col: Vec3::new(1.6, 1.25, 0.8) * bright, ..Default::default() });
        }
    }
}
