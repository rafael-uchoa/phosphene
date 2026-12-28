//! The first thing one sees, while there is nothing to see yet. The graphics card has to get to know every place before the
//! first step, and the very first time that takes a while. So a small light breathes in the dark. For every place that is ready
//! another one appears around it, and when all of them are there they run together and go out.
use crate::game::{Dice, ease, ease_in, lch, near, places};
use crate::sys::win::Paint;
use glam::{Vec2, Vec3};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const N: usize = places::ALL.len();
/// More places than there are: nobody needs a light to wait by any longer.
pub const GO: u32 = 1000;
/// a hue for each of them
const HUES: [f32; N] = [0.80, 0.36, 0.52, 0.17, 0.97, 0.07, 0.62, 0.86, 0.72, 0.22];

pub struct Dawn {
    /// how many places are ready
    ready: Arc<AtomicU32>,
    t: f32,
    lit: [f32; N],
    gone: f32,
    over: bool,
    light: Vec<Vec3>,
    px: Vec<u32>,
    dice: Dice,
    /// from the root of a light to what a screen wants for it
    curve: Vec<f32>,
}
impl Dawn {
    pub fn new(ready: Arc<AtomicU32>) -> Dawn {
        let curve = (0..2048)
            .map(|i| {
                let x = (i as f32 / 2047.0).powi(2);
                255.0 * if x < 0.003_130_8 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }
            })
            .collect();
        Dawn { ready, t: 0.0, lit: [0.0; N], gone: 0.0, over: false, light: vec![], px: vec![], dice: Dice(7), curve }
    }
}
/// A soft point, `s` wide, in a square picture of light.
fn blob(light: &mut [Vec3], n: i32, at: Vec2, s: f32, col: Vec3) {
    // (beyond that there is nothing left of it, exactly nothing: nobody shall see where the picture ends)
    const FAR: f32 = 5.0;
    let r = s * FAR;
    let from = |v: f32| ((v - r).floor() as i32).clamp(0, n);
    let to = |v: f32| ((v + r).ceil() as i32 + 1).clamp(0, n);
    for y in from(at.y)..to(at.y) {
        for x in from(at.x)..to(at.x) {
            let d = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - at).length_squared() / (s * s);
            if d < FAR * FAR {
                let edge = 1.0 - d / (FAR * FAR);
                light[(y * n + x) as usize] += col * (0.80 * (-d * 3.2).exp() + 0.30 * (-d.sqrt() * 1.7).exp()) * edge * edge;
            }
        }
    }
}
impl Paint for Dawn {
    fn paint(&mut self, dt: f32, size: (i32, i32)) -> Option<(i32, &[u32])> {
        if self.over {
            return None;
        }
        let ready = self.ready.load(Relaxed);
        self.t += dt;
        for (k, l) in self.lit.iter_mut().enumerate() {
            *l = near(*l, (ready > k as u32) as u32 as f32, 5.0, dt);
        }
        // whoever has everything ready at once gets to see hardly any of it
        let seen = ease_in(0.45, 1.8, self.t);
        if ready >= GO {
            self.gone += dt / if seen > 0.1 { 0.6 } else { 0.05 };
        }
        self.over = self.gone >= 1.0;
        let u = size.0.min(size.1).max(0) as f32;
        let (ring, small, big) = (u * 0.075, u * 0.0036, u * 0.0135);
        let n = ((ring + small * 5.0).max(big * 5.0) * 2.0) as i32 + 4;
        self.light.clear();
        self.light.resize((n * n) as usize, Vec3::ZERO);
        let mid = Vec2::splat(n as f32 * 0.5);
        let much = if self.over { 0.0 } else { seen * (1.0 - ease_in(0.35, 1.0, self.gone)) };
        if much > 0.0 {
            // (slowly in, slowly out)
            let breath = 0.62 + 0.38 * (self.t * std::f32::consts::TAU / 4.6 - 1.2).sin();
            let come = ease(self.gone / 0.6);
            blob(&mut self.light, n, mid, big * (1.0 + 0.10 * breath), lch(0.90, 0.055, 0.82) * much * (0.9 * breath + 0.9 * come));
            for k in 0..N {
                let a = (k as f32 / N as f32 - 0.25) * std::f32::consts::TAU + self.t * 0.09 + 1.6 * come * come;
                let at = mid + Vec2::from_angle(a) * ring * (1.0 - come);
                blob(&mut self.light, n, at, small * (0.6 + 0.4 * self.lit[k]), lch(0.80, 0.13, HUES[k]) * much * self.lit[k] * (1.1 - come));
            }
        }
        self.px.clear();
        for l in &self.light {
            // (a grain finer than one step: otherwise one would see the steps in something so dark)
            let grain = self.dice.roll();
            let c = |v: f32| if v <= 1e-6 { 0 } else { (self.curve[((v.min(1.0)).sqrt() * 2047.0) as usize] + grain).min(255.0) as u32 };
            self.px.push(c(l.x) << 16 | c(l.y) << 8 | c(l.z));
        }
        Some((n, &self.px))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comes_and_goes_and_leaves_nothing_behind() {
        let ready = Arc::new(AtomicU32::new(0));
        let mut d = Dawn::new(ready.clone());
        let sum = |p: &[u32]| p.iter().map(|v| (v & 255) as u64).sum::<u64>();
        // black at first, then light, and never any at the edge
        let mut most = 0;
        for i in 0..400 {
            ready.store(i / 40, Relaxed);
            let (n, p) = d.paint(1.0 / 60.0, (1920, 1080)).unwrap();
            assert!(p.len() == (n * n) as usize && p[..n as usize].iter().all(|v| *v == 0));
            if i < 20 {
                assert_eq!(sum(p), 0);
            }
            most = most.max(sum(p));
        }
        assert!(most > 10_000, "{most}");
        // the last picture is black, and then there are no more of them
        ready.store(GO, Relaxed);
        let (mut last, mut k) = (u64::MAX, 0);
        while let Some((_, p)) = d.paint(1.0 / 60.0, (1920, 1080)) {
            last = sum(p);
            k += 1;
        }
        assert!(last == 0 && k < 60, "{last} {k}");
        // everything was ready before one could see anything: gone within a moment, and a window without a size is no trouble
        let mut d = Dawn::new(ready);
        assert!((0..8).any(|_| d.paint(1.0 / 60.0, (0, 0)).is_none()));
    }
}
