//! The city in five directions. It is a cut through a lattice of five dimensions, and the wheel moves the cut.
//! Over it swims the one who came out of the sea before one: up here it is a constellation.
use super::*;
use crate::gfx::Band;
use glam::{Vec2, Vec4};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const S: f32 = 30.0;
/// Where one comes out of the water, and how much room there is.
const SQUARE: Vec3 = Vec3::new(0.0, 15.0, -96.0);
/// How far the house in the heart is from its middle to its walls.
const TOWER: f32 = 3.4;
/// The cut goes through a corner of the lattice when the wheel is here.
const RIGHT: f32 = 1.7;

/// Out of the water, up between the houses, and then round and round.
const RISE: [[f32; 3]; 5] = [[0.0, -30.0, -96.0], [0.0, -6.0, -96.0], [0.0, 20.0, -95.0], [5.0, 43.0, -88.0], [22.0, 60.0, -68.0]];
const ROUND: [[f32; 3]; 10] = [[47.0, 68.0, -43.0], [66.0, 72.0, -8.0], [62.0, 74.0, 34.0], [30.0, 78.0, 64.0], [-14.0, 80.0, 70.0], [-52.0, 76.0, 42.0], [-68.0, 70.0, 2.0], [-55.0, 64.0, -38.0], [-22.0, 60.0, -64.0], [16.0, 62.0, -64.0]];
fn sky_way(u: f32) -> (Vec3, Vec3) {
    whale::course(|i| Vec3::from_array(if i < RISE.len() { RISE[i] } else { ROUND[(i - RISE.len()) % ROUND.len()] }), u)
}

fn e(j: usize) -> Vec2 {
    let a = TAU / 5.0 * j as f32;
    // (the shader counts them in the same order: 0, 1, 2, -2, -1 fifths of a turn)
    Vec2::new(a.cos(), a.sin())
}
/// Somebody who goes along the streets.
#[derive(Default)]
struct Walk {
    at: Vec2,
    on: usize,
    /// which way along it, 1 or -1
    way: f32,
    /// the street before this one, and where that was left
    left: (usize, Vec2),
    begun: bool,
}
impl Walk {
    /// how far to the side of the middle of the nearest street of that direction
    fn off(&self, j: usize, ph: &[f32; 5]) -> f32 {
        let s = self.at.dot(e(j)) / S + ph[j];
        (s - s.round()) * S
    }
    fn go(&mut self, to: Vec2, ph: &[f32; 5], far: f32) {
        let d = (to - self.at).normalize_or(Vec2::Y);
        let good = |j: usize| e(j).perp().dot(d);
        if !self.begun {
            self.begun = true;
            self.on = (0..5).min_by(|a, b| self.off(*a, ph).abs().total_cmp(&self.off(*b, ph).abs())).unwrap_or(0);
            (self.way, self.left) = (good(self.on).signum(), (9, Vec2::ZERO));
        }
        // At a crossing: the street that leads there more directly, but not the one it has just come from. In between it never turns round:
        // the nearest spot to where it wants to go may be in the middle of a street, and there it would stay for ever
        for j in 0..5 {
            let came = j == self.left.0 && self.at.distance(self.left.1) < 1.0 + 2.0 * far;
            if j != self.on && !came && self.off(j, ph).abs() < far + 0.05 && good(j).abs() > self.way * good(self.on) + 0.02 {
                self.left = (self.on, self.at);
                (self.on, self.way) = (j, good(j).signum());
            }
        }
        self.at += e(self.on).perp() * self.way * far;
        self.at -= e(self.on) * self.off(self.on, ph);
    }
}
pub struct City {
    t: f32,
    inside: f32,
    first: bool,
    shift: [f32; 2],
    phases: [f32; 5],
    /// how much everything beats together
    one: f32,
    /// how long the rings have shared a middle, and since when they do for good
    held: f32,
    right: Option<f32>,
    /// how long one has been in the heart
    here: f32,
    /// how the cut moves by itself, and whether it is on its way back
    tide: Tide,
    back: bool,
    /// the other light has gone in, and waits there
    led: bool,
    /// one is close to the open window: no need to run any more
    calm: f32,
    walk: Walk,
    /// for how long one has tried to follow it and has not come nearer
    lost: f32,
    /// the constellation: how far it has swum, when it sings again
    far: f32,
    song: f32,
    verse: usize,
    /// how near the heart is
    heart: f32,
}
impl City {
    pub fn new() -> City {
        City { t: 0.0, inside: 0.0, first: true, shift: [RIGHT, 0.6], phases: [0.5; 5], one: 0.0, held: 0.0, right: None, here: 0.0, tide: Tide::default(), back: false, led: false, calm: 0.0, walk: Walk::default(), lost: 0.0, far: 0.6, song: 2.5, verse: 0, heart: 0.0 }
    }
    /// The window in the heart: its middle, and which way it leads in.
    fn window() -> (Vec3, Quat) {
        let n = e(4);
        (Vec3::new(n.x * TOWER, 1.5, n.y * TOWER), Quat::from_rotation_y((-n.x).atan2(-n.y)))
    }
    fn open(&self) -> f32 {
        ease_in(2.6, 5.0, self.right.unwrap_or(0.0))
    }
    /// Every cut has its own hour. Far from the right one it is night, on the way there it gets green, then red, and only where all five
    /// agree it is morning.
    fn hour(&self) -> Vec4 {
        let u = self.shift[0].abs();
        let (green, dusk, dawn) = (1.0 - ease_in(1.15, 1.60, u), 1.0 - ease_in(0.62, 1.05, u), 1.0 - ease_in(0.05, 0.50, u));
        Vec4::new(1.0 - green, green * (1.0 - dusk), dusk * (1.0 - dawn), dawn)
    }
}
impl World for City {
    fn name(&self) -> &'static str {
        "city"
    }
    fn start(&self) -> (Vec3, Quat) {
        (Vec3::new(0.0, 1.7, -96.0), Quat::IDENTITY)
    }
    fn arrival(&self) -> (Vec3, Quat) {
        (Vec3::new(SQUARE.x, 0.0, SQUARE.z), Quat::from_rotation_x(-FRAC_PI_2))
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        self.t += dt;
        self.first = self.inside < 0.03;
        if !c.outside {
            self.inside += dt;
        }
        let me = c.me.at();
        let home = Vec2::new(me.x, me.z).length();
        self.heart = if c.outside { 0.0 } else { 1.0 - ease_in(16.0, 100.0, home) };
        if !c.outside {
            // ---- the heart
            self.here += if home < 26.0 { dt } else { 0.0 };
            // the cut moves by itself: in the streets to and fro, in the heart to where it is right
            self.back = if self.back { c.axis.want > 0.05 } else { c.axis.want > 2.0 * RIGHT };
            let (to, fast) = match self.here {
                _ if self.right.is_some() => (RIGHT, 0.0),
                t if t > 2.0 && home < 40.0 => (RIGHT, 0.044),
                _ => (if self.back { 0.0 } else { 2.0 * RIGHT + 0.05 }, 0.022),
            };
            self.tide.tick(c, to, fast, if self.here > 32.0 { 8.0 } else { 20.0 });
            let off = c.axis.at - RIGHT;
            self.held = if off.abs() < 0.07 && home < 34.0 { self.held + dt } else { 0.0 };
            if self.right.is_none() && self.held > 0.7 {
                self.right = Some(0.0);
                c.cues.push(Cue::Open(1.0));
                for j in 0..5 {
                    c.cues.push(Cue::Note { step: [0, 2, 4, 6, 9][j], loud: 0.7, at: Vec3::new(e(j).x * 9.0, 4.0, e(j).y * 9.0), voice: Voice::Bell });
                }
                c.pulses.push(Pulse { at: Vec3::new(0.0, 1.0, 0.0), age: 0.0, strong: 1.4, hue: 0.14, speed: 22.0, wide: 1.6 });
            }
            if let Some(t) = &mut self.right {
                *t += dt;
            }
        }
        self.calm = near(self.calm, self.open() * (1.0 - ease_in(7.0, 14.0, home)), 3.0, dt);
        // once it is right it stays right
        let u = if self.right.is_some() { near(self.shift[0], 0.0, 3.0, dt) } else { RIGHT - c.axis.at };
        self.shift[0] = if c.outside { RIGHT } else { u };
        let v = 0.6 * (self.shift[0] / RIGHT).clamp(-1.0, 1.0);
        for j in 0..5 {
            let a = TAU * 2.0 * j as f32 / 5.0;
            self.phases[j] = 0.5 + self.shift[0] * a.cos() + v * a.sin();
        }
        let nearly = if self.right.is_some() { 1.0 } else { 0.55 * (-(self.shift[0] / 0.16).powi(2)).exp() };
        self.one = near(self.one, nearly, 1.2, dt);
        // ---- the constellation waits over the water until one is there
        let most = if self.inside > 0.4 { f32::MAX } else { 2.2 };
        self.far = (self.far + dt * 4.2 / 34.0).min(most);
        if c.outside {
            return;
        }
        self.song -= dt;
        if self.song < 0.0 {
            let (at, go) = sky_way(self.far);
            let step = [0, 4, 2, 5, 3, 7, 4, 9][self.verse % 8];
            self.verse += 1;
            self.song = 7.0;
            let mouth = at + go.normalize_or(Vec3::X) * 15.0;
            c.pulses.push(Pulse { at: mouth, age: 0.0, strong: 0.7, hue: sing::hue_of(step) + 0.05, speed: 26.0, wide: 1.5 });
            c.cues.push(Cue::Note { step, loud: 0.6, at: mouth, voice: Voice::Low });
        }
        // ---- the other light goes along the streets, and waits at the corners
        let g = &mut c.guide;
        g.shine = 1.0;
        let flat = Vec2::new(me.x, me.z);
        let w = &mut self.walk;
        let far = w.at.distance(flat);
        // whoever goes on and on and does not get nearer has a house in the way: it comes and fetches them
        self.lost = if far < 12.0 { 0.0 } else { self.lost + if c.hands.wish.length() > 0.1 { dt } else { 0.0 } };
        if !w.begun || far > 46.0 || self.lost > 4.0 {
            (w.at, w.begun, self.lost) = (flat, false, 0.0);
        }
        g.goal = if home < 27.0 || w.at.length() < 21.0 {
            let (at, turn) = City::window();
            let out = turn * -Vec3::Z;
            if self.right.is_some() {
                // around the house, if one stands on the wrong side of it
                let (a, b) = (flat.x.atan2(flat.y), out.x.atan2(out.z));
                let d = (b - a + PI).rem_euclid(TAU) - PI;
                // (it comes out again only for somebody who has gone around the corner. If it went to and fro, one would run in circles)
                self.led = self.open() > 0.9 && d.abs() < if self.led { 0.8 } else { 0.4 };
                if d.abs() > 0.4 && !self.led && home < 20.0 {
                    let a = a + d.signum() * 0.75;
                    Vec3::new(a.sin() * 7.0, 2.1, a.cos() * 7.0)
                } else {
                    at + out * if self.led { -4.6 } else { 1.9 } + Vec3::Y * 0.25
                }
            } else {
                // slowly around the house, in and out between the rings: look, they belong together
                let a = flat.x.atan2(flat.y) + mix(0.35, 0.85, ease_in(6.0, 12.0, home));
                let r = 11.4 + 1.6 * (self.t * 0.55).sin();
                Vec3::new(a.sin() * r, 2.7 + 0.8 * (self.t * 0.43).sin(), a.cos() * r)
            }
        } else {
            if w.at.distance(flat) < 12.0 {
                w.go(Vec2::ZERO, &self.phases, 10.5 * dt);
            } else {
                w.go(Vec2::ZERO, &self.phases, 0.0);
            }
            Vec3::new(w.at.x, 2.1, w.at.y)
        };
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        let all = ease_in(0.0, 6.0, self.right.unwrap_or(0.0));
        f.w[0] = Vec4::new(self.first as u32 as f32, (self.inside > 0.0) as u32 as f32, 0.8 * all, 0.0);
        for j in 0..5 {
            f.w[20 + j].x = self.phases[j];
        }
        f.w[2] = Vec4::new(0.0, self.one, 0.0, 0.0);
        f.w[3] = Vec4::new((self.open() > 0.98) as u32 as f32, all, 0.0, 0.0);
        f.w[4] = Vec4::new(SQUARE.x, SQUARE.z, SQUARE.y, 0.0);
        f.w[5] = self.hour();
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        for j in 0..5 {
            t[j] = self.phases[j] - 0.5;
        }
        t[5..9].copy_from_slice(&[self.one, self.right.is_some() as u32 as f32, self.heart, self.open()]);
        t
    }
    fn step(&self, s: &mut Step) {
        // (out of the water one comes slowly to one's feet)
        let up = if self.inside > 0.0 { self.inside } else { 9.0 };
        s.weight = 9.0;
        s.hover = 1.65;
        s.spring = mix(2.2, 6.0, ease(up / 1.8));
        s.speed = mix(7.5, 3.6, self.calm);
        s.lift = 16.0;
        s.radius = mix(0.02, 0.4, ease(up / 0.9));
        s.right = mix(1.6, 5.0, ease(up / 4.0));
    }
    fn field(&self) -> bool {
        true
    }
    fn bands(&self, way: &mut Vec<Vec4>, bands: &mut Vec<Band>) {
        let (at, go) = sky_way(self.far);
        whale::Stars::new(self.t).bands(at, whale::heading(go, sky_way(self.far + 0.12).1), 1.8, 0.6 + 0.5 * self.one, way, bands);
    }
    fn motes(&self, out: &mut Vec<Mote>) {
        let (at, go) = sky_way(self.far);
        whale::Stars::new(self.t).motes(at, whale::heading(go, sky_way(self.far + 0.12).1), 1.8, 1.5, self.t, out);
    }
    fn wants(&self) -> Want {
        if self.right.is_none() && self.here > 5.0 { Want::Turn } else { Want::Nothing }
    }
    fn moment(&self) -> bool {
        self.right.is_some_and(|t| t > 1.5)
    }
    fn door(&self) -> Option<Door> {
        let (at, turn) = City::window();
        (self.open() > 0.0).then(|| Door { at, turn, wide: 1.35, open: self.open(), shape: 1.0, ..Default::default() })
    }
    fn next(&self) -> Option<&'static str> {
        Some("rooms")
    }
}
/// From wherever it begins, the other light finds its way through the streets to the heart, and without going far out of its way.
#[test]
fn every_street_leads_there() {
    let mut r = 1u32;
    let mut any = || {
        r = r.wrapping_mul(1664525).wrapping_add(1013904223);
        (r >> 8) as f32 / (1u32 << 24) as f32
    };
    for n in 0..3000 {
        let u = [RIGHT, 1.2, 0.5, 0.0, -0.7][n % 5];
        let ph: [f32; 5] = std::array::from_fn(|j| {
            let a = TAU * 2.0 * j as f32 / 5.0;
            0.5 + u * a.cos() + 0.6 * (u / RIGHT).clamp(-1.0, 1.0) * a.sin()
        });
        let (a, l) = (any() * TAU, 30.0 + 130.0 * any());
        let mut w = Walk { at: Vec2::new(a.cos(), a.sin()) * l, ..Default::default() };
        let (mut far, step) = (0.0, 10.5 / [240.0, 60.0, 30.0][n % 3]);
        while w.at.length() > 21.0 {
            w.go(Vec2::ZERO, &ph, step);
            far += step;
            assert!(far < l * 4.0 + 60.0, "it got lost from {a} {l} at {u}");
        }
    }
}
