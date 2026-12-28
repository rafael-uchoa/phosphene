//! Eigengrau: closed eyes, and the patterns the brain makes when it is bored. They stick to the eye until one notices that they do not.
use super::*;
use crate::gfx::ink;
use glam::Vec4;
use std::f32::consts::{PI, TAU};

const SKINS: usize = 10;
const INNER: f32 = 1.9;
const OUTER: f32 = 15.0;

#[derive(Clone, Copy, Default)]
struct Skin {
    r: f32,
    born: f32,
    around: f32,
    waves: [f32; 3],
    twist: f32,
    phase: [f32; 3],
    drift: [f32; 3],
    /// how far the phases have gone on in this picture
    on: [f32; 3],
    hue: f32,
}
/// The same place once more, and this time one is the one who waits. The other light is oneself, as one was in the first minutes.
#[derive(Default)]
struct Again {
    first: Vec<trace::First>,
    /// how far the other one has got: which moment of the first minutes
    at: f32,
    /// it has noticed that somebody is there
    woken: f32,
    speed: f32,
    alone: f32,
    /// it is through, and since when
    gone: f32,
    sung: usize,
}
pub struct Grey {
    again: Option<Again>,
    t: f32,
    /// seconds since the pattern stayed behind when one turned the head
    awake: Option<f32>,
    deep: f32,
    turned: f32,
    /// the pattern's own turn while it still hangs on the eye
    hang: Quat,
    was_hang: Quat,
    skins: [Skin; SKINS],
    dice: Dice,
    born: u32,
    open: f32,
    want: f32,
    at_end: f32,
    axis: f32,
    /// in this picture: by how much the hidden axis has turned, how much smaller everything was before
    turning: f32,
    shrunk: f32,
    beat: f32,
    along: f32,
    /// the name of it all, as strokes, and where whoever looks is
    name: Vec<Vec<(glam::Vec2, f32)>>,
    me: Vec3,
    /// the way somebody went ahead the last time: how far, where, and what was sung there
    led: Option<Vec<(f32, glam::Vec2)>>,
    songs: Vec<(f32, i32)>,
}
/// How far it is to the end.
const LONG: f32 = 118.0;

impl Grey {
    pub fn new() -> Grey {
        let mut g = Grey { again: None, t: 0.0, awake: None, deep: 0.0, turned: 0.0, hang: Quat::IDENTITY, was_hang: Quat::IDENTITY, skins: [Skin::default(); SKINS], dice: Dice(7), born: 0, open: 0.0, want: 0.0, at_end: 0.0, axis: 0.0, turning: 0.0, shrunk: 1.0, beat: 0.0, along: 0.0, name: vec![], me: Vec3::ZERO, led: None, songs: vec![] };
        g.name = ink::chains("phosphene");
        for i in 0..SKINS {
            let r = INNER * (OUTER / INNER).powf(i as f32 / SKINS as f32);
            g.skins[SKINS - 1 - i] = g.bear(0.0, 0.0);
            g.skins[SKINS - 1 - i].r = r;
        }
        g.sort();
        g
    }
    pub fn again() -> Grey {
        let mut g = Grey::new();
        g.awake = Some(60.0);
        g.deep = 1.0;
        g.t = 30.0;
        g.name.clear();
        g.again = Some(Again::default());
        g
    }
    /// What happens when one is the one who knows the way.
    fn lead(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        let me = c.me.at();
        let Some(a) = &mut self.again else { return };
        if a.first.is_empty() {
            a.first = small_steps(&c.trace.first);
            c.guide.put(Vec3::new(0.0, 0.0, -0.4));
        }
        c.guide.hue = 0.60;
        c.guide.shine = 1.0;
        let last = a.first.len() - 1;
        let far = me.distance(c.guide.at);
        // ---- it sleeps until somebody comes close, or sings
        if a.woken == 0.0 {
            c.guide.goal = Vec3::new(0.0, -0.1 + 0.1 * (self.t * 0.8).sin(), 0.0);
            c.guide.mood = 0.0;
            if self.t > 33.0 && (far < 4.2 || c.sung.is_some()) || self.t > 52.0 {
                a.woken = 1e-3;
                c.guide.sing(0, c.pulses, c.cues);
            }
            return;
        }
        a.woken += dt;
        if a.gone > 0.0 {
            a.gone += dt;
            // over there it is bright, and it does not look back for long
            c.guide.goal = Vec3::new(1.5 * (a.gone * 0.8).sin(), 0.4 + a.gone * 0.35, LONG + 2.0 + a.gone * 4.0);
            return;
        }
        // ---- it goes the way one went. Not without somebody to follow
        let z = c.guide.at.z;
        let led = me.z > z - 1.5 && far < 26.0;
        a.alone = if led { 0.0 } else { a.alone + dt };
        let want = if a.woken < 2.5 { 0.0 } else if led || a.alone > 9.0 { 1.0 } else { 0.0 };
        a.speed = near(a.speed, want, 1.6, dt);
        a.at = (a.at + a.speed * dt / 0.2).min(last as f32);
        let k = a.at as usize;
        let p = a.first[k].at.lerp(a.first[(k + 1).min(last)].at, a.at.fract());
        c.guide.goal = p;
        while a.sung <= k {
            if let Some(s) = a.first[a.sung].sung {
                c.guide.sing(s, c.pulses, c.cues);
            }
            a.sung += 1;
        }
        // ---- the eye opens for the small one, and only for the small one
        if z > LONG - 14.0 {
            self.at_end += dt;
            if c.sung.is_some() || self.at_end > 5.0 && self.want < 0.2 || self.at_end > 9.0 {
                if self.want < 0.5 {
                    c.cues.push(Cue::Open(0.8));
                }
                self.want = 0.52;
            }
        }
        if a.at >= last as f32 - 0.01 && self.open > 0.42 {
            a.gone = dt;
        }
    }
    fn sort(&mut self) {
        self.skins.sort_by(|a, b| a.r.total_cmp(&b.r));
    }
    /// A new skin, inside of all the others.
    fn bear(&mut self, z: f32, along: f32) -> Skin {
        self.born += 1;
        let d = &mut self.dice;
        let k = self.born;
        // the forms take turns: rings, spirals, honeycomb, cobweb, star
        let kinds: [([f32; 3], f32); 6] = [([1.0, 0.0, 0.12], 0.0), ([0.25, 1.0, 0.0], 0.0), ([1.0, 1.0, 1.0], 0.0), ([0.0, 1.0, 1.0], 0.0), ([1.0, 0.75, 0.75], -0.577), ([1.0, 1.0, 0.4], 0.35)];
        // at first the simple ones
        let i = if along < 0.02 { (k / 3 % 2) as usize } else { (k / 2) as usize % kinds.len() };
        let (w, tw) = kinds[i];
        let around = [6.0, 8.0, 10.0, 12.0, 9.0, 7.0][(k / 2) as usize % 6] + (along * 4.0).floor();
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        Skin {
            r: INNER,
            born: z,
            around,
            waves: w,
            twist: tw * s + d.between(-0.08, 0.08),
            phase: [d.roll() * TAU, d.roll() * TAU, d.roll() * TAU],
            drift: [-d.between(0.5, 1.4), d.between(-0.7, 0.7), d.between(-0.7, 0.7)],
            on: [0.0; 3],
            hue: 0.78 + k as f32 * 0.061 + along * 0.5,
        }
    }
    /// Where the other light goes: the way somebody went ahead once, or the middle.
    fn way(&self, z: f32) -> (f32, f32) {
        let p = path(z);
        let Some(l) = self.led.as_ref().filter(|l| l.len() > 1) else { return p };
        let i = l.partition_point(|q| q.0 < z).clamp(1, l.len() - 1);
        let (a, b) = (l[i - 1], l[i]);
        let q = a.1.lerp(b.1, ((z - a.0) / (b.0 - a.0).max(1e-3)).clamp(0.0, 1.0));
        // (towards the end everybody goes through the middle)
        let k = ease_in(LONG - 4.0, LONG - 16.0, z);
        (mix(p.0, q.x, k), mix(p.1, q.y, k))
    }
    fn middle(&self) -> f32 {
        self.awake.map_or(0.0, |t| ease_in(0.0, 4.5, t))
    }
}
impl World for Grey {
    fn name(&self) -> &'static str {
        "grey"
    }
    fn id(&self) -> &'static str {
        if self.again.is_some() { "hello" } else { "grey" }
    }
    fn start(&self) -> (Vec3, Quat) {
        if self.again.is_some() { (Vec3::Z * 11.0, Quat::from_rotation_y(PI)) } else { (Vec3::ZERO, Quat::IDENTITY) }
    }
    fn arrival(&self) -> (Vec3, Quat) {
        (Vec3::Z * 13.0, Quat::from_rotation_y(PI))
    }
    fn over(&self) -> f32 {
        // one closes one's eyes
        self.again.as_ref().map_or(0.0, |a| (a.gone - 5.0) / 6.0).clamp(0.0, 1.0)
    }
    fn eye(&self, e: &mut Eye) {
        e.lids = ease(self.over());
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        self.t += dt;
        let me = c.me.at();
        self.me = me;
        let z = if self.awake.is_some() { me.z } else { 0.0 };
        let along = (z / LONG).clamp(0.0, 1.0);
        self.along = along;
        // ---- it hangs on the eye, a little late
        self.was_hang = self.hang;
        self.turned += c.hands.turn[0].abs() + c.hands.turn[1].abs();
        match &mut self.awake {
            None => {
                self.hang = self.hang.slerp(c.me.rot, 1.0 - (-7.0 * dt).exp());
                if (self.t > 9.0 && self.turned > 1.2) || self.t > 20.0 {
                    // ahead is wherever one looks right now
                    *c.twist = Some(self.hang.inverse());
                    self.hang = Quat::IDENTITY;
                    self.was_hang = Quat::IDENTITY;
                    self.awake = Some(0.0);
                }
            }
            Some(t) => *t += dt,
        }
        self.deep = self.middle();
        // ---- the skins grow outwards, always
        self.turning = c.axis.at - self.axis;
        self.axis = c.axis.at;
        self.beat = c.beat;
        let grow = 0.105 + 0.05 * c.env[0] + 0.02 * along;
        self.shrunk = (-grow * dt).exp();
        for i in 0..SKINS {
            self.skins[i].r /= self.shrunk;
            for k in 0..3 {
                self.skins[i].on[k] = self.skins[i].drift[k] * dt * (0.8 + 0.8 * c.env[1 + k]);
                self.skins[i].phase[k] += self.skins[i].on[k];
            }
            if self.skins[i].r > OUTER {
                self.skins[i] = self.bear(z, along);
            }
        }
        self.sort();
        if self.again.is_some() {
            if !c.outside {
                self.lead(c);
            }
            self.open = near(self.open, self.want, 1.1, dt);
            return;
        }
        // ---- the one who waits at the end
        let awake = self.awake.unwrap_or(0.0);
        if awake > 2.5 && !c.outside {
            c.guide.shine = 1.0;
            let ahead = (me.z + 7.0 + 2.0 * (self.t * 0.4).sin()).min(LONG - 1.6);
            if self.led.is_none() {
                (self.led, self.songs) = lead_of(&c.trace.led);
            }
            let p = self.way(ahead);
            c.guide.goal = Vec3::new(p.0, p.1, ahead);
            // (it sings where somebody sang)
            if let Some((_, s)) = self.songs.iter().position(|s| s.0 < c.guide.at.z && awake > 4.0).map(|i| self.songs.remove(i)) {
                c.guide.sing(s, c.pulses, c.cues);
            }
            if self.open > 0.9 {
                // it goes first
                c.guide.goal = Vec3::new(0.0, 0.3, LONG + 5.0);
            }
            if awake < 2.6 {
                let p = path(me.z + 38.0);
                c.guide.put(Vec3::new(p.0, p.1, me.z + 38.0));
            }
        }
        // ---- the eye that opens, inside
        if me.z > LONG - 16.0 {
            self.at_end += dt;
            self.want = self.want.max(0.06);
            if c.sung.is_some() {
                self.want = (self.want + 0.34).min(1.0);
                c.cues.push(Cue::Open(self.want));
            }
            // nobody has to find out anything to get on
            if self.at_end > 14.0 {
                self.want = 1.0;
            }
        }
        self.open = near(self.open, self.want, 1.5, dt);
        if self.want >= 1.0 && self.open > 0.995 {
            self.open = 1.0;
        }
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        let glow = ease_in(4.0, 12.5, self.t);
        f.w[0] = Vec4::new(self.deep, glow, LONG, mix(1.0, 0.35, self.deep) * ease_in(0.3, 5.0, self.t));
        f.w[1] = Vec4::from_array(self.hang.to_array());
        f.w[2] = Vec4::from_array(self.was_hang.to_array());
        f.w[3] = Vec4::new(0.35 * self.deep, 0.22, self.shrunk, 0.0);
        let all = (OUTER / INNER).ln();
        for (i, s) in self.skins.iter().enumerate() {
            let a = (s.r / INNER).ln() / all;
            // the ones further out are further away in the mind, too
            let much = ease_in(0.0, 0.2, a) * (1.0 - ease_in(0.25, 1.0, a) * 0.8) * (1.0 - ease_in(0.8, 1.0, a));
            f.w[8 + i * 3] = Vec4::new(s.r, much, s.born, s.around);
            f.w[9 + i * 3] = Vec4::new(s.waves[0], s.waves[1], s.waves[2], s.twist + self.axis);
            f.w[10 + i * 3] = Vec4::new(s.phase[0], s.phase[1], s.phase[2], s.hue + self.t * 0.012);
            f.w[38 + i] = Vec4::new(s.on[0], s.on[1], s.on[2], self.turning);
        }
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        t[..5].copy_from_slice(&[self.deep, self.along, self.open, self.t, self.again.as_ref().map_or(0.0, |a| a.gone)]);
        t
    }
    fn step(&self, s: &mut Step) {
        s.weight = 0.0;
        s.ups = 0.0;
        s.speed = 7.5 * self.deep;
        s.grip = 2.2;
        s.drag = 1.4;
        s.radius = 0.35;
        s.right = 3.0;
    }
    fn wants(&self) -> Want {
        match self.awake {
            _ if self.again.is_some() => Want::Nothing,
            None if self.t > 7.5 => Want::Look,
            Some(t) if t > 5.5 && self.along < 0.05 => Want::Fly,
            Some(_) if self.at_end > 1.5 && self.want < 1.0 => Want::Sing,
            _ => Want::Nothing,
        }
    }
    fn moment(&self) -> bool {
        self.again.is_none() && self.open > 0.6
    }
    /// The name of it all. It hangs on the eye like the pattern, and stays behind with it; then one flies through.
    fn bands(&self, way: &mut Vec<Vec4>, bands: &mut Vec<Band>) {
        let written = (self.t - 2.2) / 3.6;
        if self.name.is_empty() || written <= 0.0 || self.me.z > 12.0 {
            return;
        }
        const HIGH: f32 = 0.60;
        const FAR: f32 = 7.0;
        let mid = ink::wide("phosphene") * 0.5;
        let loose = self.awake.unwrap_or(0.0);
        for (k, l) in self.name.iter().enumerate() {
            let first = way.len();
            // each stroke lets go in its own way
            let mut d = Dice(k as u32 * 77 + 5);
            let (go, turn) = (d.ball(), d.between(-0.5, 0.5));
            let (drift, a) = (go * 0.05 * loose, turn * 0.10 * loose);
            let c = l[l.len() / 2].0;
            let (s, co) = a.sin_cos();
            let (mut n, mut last) = (0, None::<(glam::Vec2, f32)>);
            for &(p, when) in l {
                // (as far as the hand has got)
                let (p, end) = match last {
                    _ if when <= written => (p, false),
                    Some((q, w)) if w < written => (q.lerp(p, (written - w) / (when - w).max(1e-5)), true),
                    _ => break,
                };
                last = Some((p, when));
                let q = p - c;
                let q = c + glam::Vec2::new(q.x * co - q.y * s, q.x * s + q.y * co);
                let mut v = Vec3::new((q.x - mid) * HIGH, (q.y - 0.5) * HIGH, FAR) + drift;
                // it makes way for whoever comes through
                let side = (v - self.me).truncate();
                let near = (-((v.z - self.me.z) / 1.6).powi(2)).exp() * ease_in(0.0, 2.0, loose);
                v += (side.normalize_or(glam::Vec2::Y) * 0.8 * near * (-side.length() * 0.6).exp()).extend(0.0);
                way.push((self.hang * v).extend(1.0));
                n += 1;
                if end {
                    break;
                }
            }
            if n > 1 {
                let bright = (1.6 + 3.4 * ease_in(4.0, 9.0, self.t)) * ease_in(2.2, 3.5, self.t) * (1.0 - ease_in(3.0, 12.0, self.me.z)) * (1.0 - 0.45 * ease_in(0.0, 20.0, loose));
                bands.push(Band { first: first as u32, n, width: 0.026, bright, hue: 0.70 + c.x * 0.018, turn: 0.0006, fine: 2, ..Default::default() });
            } else {
                way.truncate(first);
            }
        }
    }
    fn door(&self) -> Option<Door> {
        if self.open <= 0.002 {
            return None;
        }
        Some(Door { at: Vec3::new(0.0, 0.0, LONG), wide: 2.4, open: self.open, ..Default::default() })
    }
    fn next(&self) -> Option<&'static str> {
        Some("meadow")
    }
}
/// The way somebody went ahead, always onwards, a little rounded, and what they sang where.
#[allow(clippy::type_complexity)]
fn lead_of(led: &[trace::First]) -> (Option<Vec<(f32, glam::Vec2)>>, Vec<(f32, i32)>) {
    let (mut l, mut s): (Vec<(f32, glam::Vec2)>, _) = (vec![], vec![]);
    for f in led {
        if let Some(n) = f.sung {
            s.push((f.at.z, n));
        }
        if l.last().is_none_or(|q| f.at.z > q.0 + 0.6) {
            let p = path(f.at.z);
            // (never into a wall)
            l.push((f.at.z, glam::Vec2::new(p.0, p.1) + (f.at.truncate() - glam::Vec2::new(p.0, p.1)).clamp_length_max(2.4)));
        }
    }
    for _ in 0..3 {
        for i in 1..l.len().saturating_sub(1) {
            l[i].1 = (l[i - 1].1 + l[i].1 * 2.0 + l[i + 1].1) * 0.25;
        }
    }
    s.sort_by(|a, b| a.0.total_cmp(&b.0));
    // (whoever only stood there has shown nobody the way)
    let far = l.last().map_or(0.0, |q| q.0) - l.first().map_or(0.0, |q| q.0);
    if far > 50.0 { (Some(l), s) } else { (Some(vec![]), vec![]) }
}
/// The first minutes, without the long moments in which nothing happened, and always as far as the end.
fn small_steps(first: &[trace::First]) -> Vec<trace::First> {
    let mut v: Vec<trace::First> = vec![];
    let mut still = 0;
    for f in first {
        let moved = v.last().is_none_or(|l| l.at.distance(f.at) > 0.05);
        still = if moved { 0 } else { still + 1 };
        if still < 7 || f.sung.is_some() {
            v.push(*f);
        }
    }
    // (whoever came in through the back door never was here: then somebody else's steps have to do)
    let from = v.last().map_or(Vec3::ZERO, |l| l.at);
    let n = ((LONG - 1.2 - from.z).max(0.0) / 1.1) as usize;
    for i in 1..=n {
        let k = i as f32;
        let z = mix(from.z, LONG - 1.2, k / n as f32) - 1.6 * (k * 0.35).sin().max(0.0) * (1.0 - k / n as f32);
        let p = path(z);
        let side = Vec3::new((k * 0.23).sin(), (k * 0.31 + 1.0).sin() * 0.7, 0.0) * 0.6;
        let sung = if i % 23 == 9 { Some([0, 2, 4, 2, 7][i / 23 % 5]) } else { None };
        v.push(trace::First { t: 0.0, at: Vec3::new(p.0, p.1, z) + side * (1.0 - k / n as f32), turn: Quat::IDENTITY, sung });
    }
    v
}
/// Where the middle of the tunnel is. The same as `bend` in the shader.
fn path(z: f32) -> (f32, f32) {
    let w = ease_in(8.0, 40.0, z) * ease_in(LONG - 6.0, LONG - 40.0, z);
    (2.0 * (z * 0.052 + 0.4).sin() * w, 1.5 * (z * 0.041 + 2.0).sin() * w)
}
