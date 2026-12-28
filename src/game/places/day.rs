//! The long day: time is a direction, too.
use super::*;
use glam::Vec4;
use std::collections::VecDeque;

/// Metres in a second, metres in a day, metres from one leap of the ball to the next. As in the shader.
const SEC: f32 = 6.0;
const DAY: f32 = 360.0;
const BEAT: f32 = 9.6;
const EVERY: f32 = 48.0;
/// When it is morning, and when the moon comes down.
const DAWN: f32 = DAY * 0.05;
const NIGHT: f32 = DAY * 0.80;
const MOON: f32 = 7.5;
/// What the ball sings: as high as it leaps.
const TUNE: [i32; 8] = [0, 2, 4, 1, 6, 4, 2, 8];

pub struct Day {
    t: f32,
    inside: f32,
    /// the angle between the two directions, 0 .. a quarter turn
    angle: f32,
    flow: f32,
    /// where one stands: X, time
    at: [f32; 2],
    s: f32,
    was: Vec4,
    beat: f32,
    /// the moon: where along X, and where it is in the slice
    moon_x: f32,
    moon: Option<(Vec3, f32)>,
    /// where one has been: X, height, depth, time
    trail: VecDeque<Vec4>,
    late: f32,
}
impl Day {
    pub fn new() -> Day {
        Day { t: 0.0, inside: 0.0, angle: 0.0, flow: 1.0, at: [0.0, DAWN - 34.0], was: Vec4::ZERO, s: 0.0, beat: 0.0, moon_x: 0.0, moon: None, trail: VecDeque::new(), late: 0.0 }
    }
}
impl Day {
    fn pivot(&self) -> Vec4 {
        Vec4::new(self.s, self.at[0], self.at[1], self.angle)
    }
}
impl World for Day {
    fn name(&self) -> &'static str {
        "day"
    }
    fn start(&self) -> (Vec3, Quat) {
        (Vec3::new(0.0, 1.8, 0.0), Quat::from_rotation_y(1.2))
    }
    fn arrival(&self) -> (Vec3, Quat) {
        (Vec3::new(0.0, 24.0, 0.0), Quat::from_rotation_y(1.35) * Quat::from_rotation_x(0.30))
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        self.t += dt;
        self.was = self.pivot();
        if c.outside {
            // (whoever looks in from the nest sees the sun rise)
            if self.inside == 0.0 && self.at[1] < DAWN + 20.0 {
                self.at[1] += SEC * dt;
            }
            return;
        }
        self.angle = ease(c.axis.at * 0.95) * std::f32::consts::FRAC_PI_2;
        self.inside += dt;
        let me = c.me.at();
        if c.me.ext[0].z != 0.0 {
            self.at = [c.me.ext[0].y, c.me.ext[0].z];
        }
        self.s = me.x;
        let (sn, cs) = self.angle.sin_cos();
        // ---- evening comes by itself, and stays until one has seen it
        let left = NIGHT - self.at[1];
        self.flow = if left > 0.0 { (left / 30.0).clamp(0.0, 1.0) * 1.0 } else { 0.0 };
        // ---- the tune: whoever walks through time plays it, forwards and backwards
        let b = self.at[1] / BEAT;
        if b.floor() != self.beat.floor() && self.inside > 1.0 {
            let k = if b > self.beat { b.floor() } else { self.beat.floor() };
            let col = (self.at[0] / EVERY).round();
            let far = (me.z - 14.0).abs();
            let at = Vec3::new(me.x + (col * EVERY - self.at[0]) * cs, 1.0, 14.0);
            c.cues.push(Cue::Note { step: TUNE[(k as i32).rem_euclid(8) as usize], loud: 1.0 / (1.0 + far * 0.04), at, voice: Voice::Pluck });
        }
        self.beat = b;
        // ---- the moon stands at one hour of one place, and is a ball in all four directions
        if self.moon.is_none() {
            self.moon_x = self.at[0] + 27.0 * cs;
        }
        let (dx, dt4) = (self.moon_x - self.at[0], NIGHT - self.at[1]);
        let off = -dx * sn + dt4 * cs;
        let r = (MOON * MOON - off * off).max(0.0).sqrt();
        self.moon = (r > 0.4).then(|| (Vec3::new(me.x + dx * cs + dt4 * sn, MOON * 0.90, 0.0), r));
        // ---- oneself, a moment ago, and all the moments before
        self.late += dt;
        if self.late > 0.06 {
            self.late = 0.0;
            self.trail.push_back(Vec4::new(self.at[0], me.y - 0.5, me.z, self.at[1]));
            if self.trail.len() > 900 {
                self.trail.pop_front();
            }
        }
        c.guide.shine = 1.0;
        c.guide.goal = match self.moon {
            Some((m, r)) => {
                // It waits on one's own side of the moon. When one is there it goes in, and one sees it in there: so deep that it is
                // still straight ahead, and as far away, when one has come out on the other side
                let d = me - m;
                let wait = d.with_y(0.0).normalize_or(-Vec3::X) * (r + 3.0) - Vec3::Y * 2.0;
                let to = m + wait.lerp(d.normalize_or(-Vec3::X) * 0.35 * r, ease_in(13.0, 7.0, d.length() - r)) - me;
                me + to.clamp_length_max(17.0)
            }
            // it shows which way time goes
            None => me + Vec3::new(9.0, 1.3, 1.5 + 2.0 * (self.t * 0.3).sin()),
        };
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        f.w[3] = self.was;
        f.w[0] = self.pivot();
        f.w[1] = Vec4::new(self.angle, self.flow, 0.0, 1.0);
        f.w[2] = self.moon.map_or(Vec4::ZERO, |(m, r)| m.extend(r));
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        t[..4].copy_from_slice(&[self.at[1] / DAY, self.angle / std::f32::consts::FRAC_PI_2, self.at[1] / BEAT, self.moon.map_or(0.0, |(m, _)| 1.0 - ease_in(8.0, 40.0, (m.x - self.s).abs()))]);
        t
    }
    fn door(&self) -> Option<Door> {
        let (m, r) = self.moon?;
        Some(Door { kind: 5.0, at: m, turn: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), wide: r, open: 1.0, end: true, scale: 3.0 / r, ..Default::default() })
    }
    fn next(&self) -> Option<&'static str> {
        Some("choir")
    }
    fn wants(&self) -> Want {
        if self.angle < 0.1 && self.inside > 12.0 { Want::Turn } else { Want::Nothing }
    }
    fn moment(&self) -> bool {
        self.angle > 1.2 && self.inside > 12.0 || self.moon.is_some_and(|(m, r)| r > 0.7 * MOON && (m.x - self.s).abs() < 24.0)
    }
    fn step(&self, s: &mut Step) {
        // (one comes down like a feather)
        s.weight = mix(2.2, 9.0, ease_in(2.5, 8.0, self.inside));
        s.hover = 1.7;
        s.spring = 6.0;
        s.speed = 7.0;
        s.grip = 5.0;
        s.drag = 3.5;
        s.lift = 18.0;
        s.radius = 0.4;
        s.right = 2.2;
    }
}
