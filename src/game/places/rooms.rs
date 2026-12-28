//! Rooms in a space that can be bent.
use super::*;
use glam::Vec4;
use std::collections::VecDeque;

const ECHO: usize = 12;

pub struct Rooms {
    t: f32,
    now: f32,
    /// the same in the last picture, and how large the ball was in it
    was: (f32, f32),
    inside: f32,
    /// how many rooms meet around an edge
    meet: f32,
    /// how space bends by itself
    tide: Tide,
    /// when, where I was, where the other one was, and through how many doors I had come, along each axis
    trail: VecDeque<(f32, Vec3, Vec3, Vec3)>,
    /// doors one has just come through. It fades
    just: Vec3,
    /// how long space has been closed; how long ago the ball woke up
    closed: f32,
    heart: Option<f32>,
    joy: f32,
    voice: f32,
    /// (of both: what is still to come)
    owed: [f32; 2],
}
impl Rooms {
    pub fn new() -> Rooms {
        Rooms { t: 0.0, now: 0.0, was: (0.0, SMALL), inside: 0.0, meet: 4.0, tide: Tide::default(), trail: VecDeque::new(), just: Vec3::ZERO, closed: 0.0, heart: None, joy: 0.0, voice: 0.0, owed: [0.0; 2] }
    }
    fn ago(&self, s: f32) -> (Vec3, Vec3, Vec3) {
        let t = self.t - s;
        self.trail.iter().rev().find(|p| p.0 <= t).or(self.trail.front()).map_or((Vec3::ZERO, Vec3::ZERO, Vec3::ZERO), |p| (p.1, p.2, p.3))
    }
}
/// The ball while nothing has happened, and when one can go into it.
const SMALL: f32 = 0.62;
const LARGE: f32 = 1.65;
impl Rooms {
    fn ball(&self) -> f32 {
        mix(SMALL, LARGE, self.heart.map_or(0.0, |t| ease_in(0.35, 5.0, t)))
    }
    /// The ball becomes the next place: both of them look the same but for the light, and the one fades into the other.
    fn is_door(&self) -> bool {
        self.heart.is_some_and(|t| t > 0.35)
    }
    fn taken(&self) -> f32 {
        self.heart.map_or(0.0, |t| ease_in(0.35, 1.25, t))
    }
}
impl World for Rooms {
    fn name(&self) -> &'static str {
        "rooms"
    }
    fn start(&self) -> (Vec3, Quat) {
        (Vec3::new(0.6, -0.4, -2.0), Quat::IDENTITY)
    }
    fn arrival(&self) -> (Vec3, Quat) {
        // in one of its doors
        (Vec3::new(0.0, -0.1, -3.95), Quat::IDENTITY)
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        self.t += dt;
        self.was = (self.now, self.ball());
        self.now = c.now;
        // the wheel: 4 is flat, 3 closes, 6 has no end
        if c.outside {
            if let Some(h) = &mut self.heart {
                *h += dt;
            }
            return;
        }
        self.inside += dt;
        // space breathes by itself: first there is more and more of it, then it closes
        let to = match self.inside {
            _ if self.heart.is_some() => c.axis.want,
            t if t < 8.0 => c.axis.want,
            t if t < 38.0 => 0.95,
            _ => -0.78,
        };
        self.tide.tick(c, to, 0.05, if self.inside > 80.0 { 12.0 } else { 25.0 });
        let a = if self.heart.is_some() { -0.75 } else { c.axis.at };
        self.meet = near(self.meet, (4.0 + a * 1.4).clamp(3.0, 5.95), 9.0, dt);
        self.closed = if self.meet < 3.06 { self.closed + dt } else { 0.0 };
        match &mut self.heart {
            Some(h) => *h += dt,
            None if self.closed > 1.2 => {
                self.heart = Some(0.0);
                c.cues.push(Cue::Open(1.0));
                for (i, s) in [0, 2, 4, 7].into_iter().enumerate() {
                    c.cues.push(Cue::Note { step: s, loud: 0.8 - i as f32 * 0.1, at: Vec3::ZERO, voice: Voice::Bell });
                }
            }
            None => {}
        }
        c.guide.shine = 1.0;
        let me = c.me.at();
        c.guide.goal = if let Some(t) = self.heart.filter(|_| self.is_door()) {
            // round and round the ball, closer and closer, and in
            let a = self.t * 0.9;
            Vec3::new(a.cos(), 0.4 * (self.t * 0.7).sin(), a.sin()) * mix(2.4, 0.25, ease_in(6.0, 10.5, t))
        } else {
            c.me.ahead() * 1.9 + me * 0.4
        };
        c.guide.goal = c.guide.goal.clamp(Vec3::splat(-2.2), Vec3::splat(2.2));
        // (these are small rooms)
        c.guide.wide = 0.46;
        let doors = c.me.ext[1].truncate();
        self.just = (self.just + self.trail.back().map_or(Vec3::ZERO, |l| doors - l.3)) * (-3.5 * dt).exp();
        self.trail.push_back((self.t, me, c.guide.at, doors));
        while self.trail.front().is_some_and(|p| p.0 < self.t - 5.0) {
            self.trail.pop_front();
        }
        self.voice = near(self.voice, 0.0, 3.0, dt);
        if c.sung.is_some() {
            self.owed = [1.0 - self.voice, (self.owed[1] + 0.25).min(1.0 - self.joy)];
        }
        self.joy = near(self.joy, 0.2, 0.4, dt);
        swell(&mut self.voice, &mut self.owed[0], dt);
        swell(&mut self.joy, &mut self.owed[1], dt);
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        let b = -2.0 * (std::f32::consts::TAU / self.meet).cos();
        // it flares up when it wakes
        let flare = self.heart.map_or(0.0, |t| 7.0 * ease_in(0.0, 0.3, t) * (-(t - 0.3).max(0.0) * 1.6).exp() + 0.5 * ease_in(0.3, 3.0, t));
        f.w[0] = Vec4::new(b / (2.0 - b), b, 1.0 + flare, 0.024);
        f.w[1] = Vec4::new(self.ball(), (self.taken() >= 1.0) as u32 as f32, ease_in(3.35, 3.02, self.meet), self.was.1);
        for k in 0..3 {
            f.w[4 + k] = Vec4::from_array(nest::free(k, self.now).to_array());
            f.w[44 + k] = Vec4::from_array(nest::free(k, self.was.0).to_array());
        }
        f.w[2] = Vec4::new(0.60, self.joy, self.voice, 0.0);
        f.w[3] = self.just.extend(0.0);
        for n in 0..ECHO {
            let (me, guide, doors) = self.ago(n as f32 * 0.22);
            // (there is one of them for every moment one has been here. None of them is suddenly there)
            let fade = if self.trail.is_empty() { 0.0 } else { (1.0 - n as f32 / ECHO as f32) * ease_in(0.0, 0.7, self.inside - n as f32 * 0.22) };
            f.w[8 + n] = me.extend(fade);
            f.w[20 + n] = guide.extend(fade);
            f.w[32 + n] = doors.extend(0.0);
        }
    }
    /// (`toSteps` in rooms.hlsl)
    fn seen(&self, eye: Vec3, at: Vec3) -> Vec3 {
        let b = -2.0 * (std::f32::consts::TAU / self.meet).cos();
        let r2 = eye.length_squared().max(1e-6);
        let g = (1.0 + b / (2.0 - b) / 16.0 * r2).max(1e-3).sqrt();
        let d = at - eye;
        eye + (d - eye * ((1.0 - 1.0 / g) * eye.dot(d) / r2)).normalize_or(d) * d.length()
    }
    fn door(&self) -> Option<Door> {
        self.is_door().then(|| Door { kind: 3.0, wide: self.ball() * nest::RIM / nest::BALL, open: self.taken(), scale: nest::BALL / self.ball(), ..Default::default() })
    }
    fn next(&self) -> Option<&'static str> {
        Some("nest")
    }
    fn moment(&self) -> bool {
        self.heart.is_some_and(|t| t > 1.4)
    }
    fn wants(&self) -> Want {
        if self.heart.is_none() && self.inside > 12.0 { Want::Turn } else { Want::Nothing }
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        t[..4].copy_from_slice(&[self.meet, ease_in(3.6, 3.02, self.meet), self.heart.map_or(0.0, |t| ease_in(0.0, 5.0, t)), self.voice]);
        t
    }
    fn step(&self, s: &mut Step) {
        s.weight = 0.0;
        s.ups = 2.0;
        s.speed = 5.0;
        s.grip = 3.0;
        s.drag = 1.8;
        s.radius = 0.45;
    }
}
