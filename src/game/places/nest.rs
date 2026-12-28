//! The nest: balls within balls, without a first and without a last one.
use super::*;
use glam::Vec4;
use std::collections::VecDeque;

/// Every ball is so many times as large as the next one further in; three kinds take turns.
const SHELL: f32 = 1.75;
const FULL: f32 = SHELL * SHELL * SHELL;
/// How large the ball is that one comes into (the outermost cuts), and how large its door is.
pub const BALL: f32 = 4.0;
pub const RIM: f32 = 4.35;
/// The directions in each kind that light can pass along: they can be brought in line.
const AXES: [Vec3; 3] = [Vec3::new(0.525_731_1, 0.0, 0.850_650_8), Vec3::new(0.0, 0.577_350_3, 0.816_496_6), Vec3::new(0.525_731_1, 0.0, 0.850_650_8)];

/// How the three kinds are turned when nobody interferes.
pub fn free(k: usize, t: f32) -> Quat {
    let (ax, v) = spin(k);
    Quat::from_axis_angle(ax, t * v + k as f32)
}
fn spin(k: usize) -> (Vec3, f32) {
    let (ax, v) = [(Vec3::new(0.3, 1.0, 0.2), 0.11), (Vec3::new(-0.8, 0.4, 0.6), -0.17), (Vec3::new(0.5, -0.3, 0.9), 0.23)][k];
    (ax.normalize(), v)
}
/// All directions that are the same as this one in a crystal of that kind.
fn same(k: usize) -> Vec<Vec3> {
    if k == 1 {
        return octa();
    }
    let mut v = vec![];
    let (a, b) = (0.525_731_1, 0.850_650_8);
    for s in [1.0, -1.0] {
        for r in [1.0, -1.0] {
            v.extend([Vec3::new(s * a, 0.0, r * b), Vec3::new(0.0, s * b, r * a), Vec3::new(s * b, r * a, 0.0)]);
        }
    }
    v
}
/// The eight corners of the cube whose mirrors `fold4` uses.
fn octa() -> Vec<Vec3> {
    let n = Vec3::new(-0.5, -std::f32::consts::FRAC_1_SQRT_2, 0.5);
    let mut v = vec![AXES[1]];
    let mut i = 0;
    while i < v.len() {
        let p = v[i];
        for q in [Vec3::new(-p.x, p.y, p.z), Vec3::new(p.x, -p.y, p.z), p - 2.0 * p.dot(n) * n] {
            if !v.iter().any(|w| w.distance(q) < 1e-3) {
                v.push(q);
            }
        }
        i += 1;
    }
    v
}
pub struct Nest {
    t: f32,
    inside: f32,
    now: f32,
    /// how many times one has been made larger
    deep: i32,
    turn: [Quat; 3],
    was: [Quat; 3],
    dirs: [Vec<Vec3>; 3],
    /// how firmly each kind is held in line
    held: [f32; 3],
    line: f32,
    l: f32,
    trail: VecDeque<(f32, Vec3)>,
    sparks: Vec<(Vec3, f32, f32)>,
    /// how large the ball in the middle is, as the logarithm of everything that has been: it appears when all is in line
    core: Option<f32>,
    /// from which side one flies in
    side: f32,
    bright: f32,
    me: Vec3,
    /// so many times too large was the other one when it came in
    came: Option<f32>,
    /// what everything is made of: painted wood (0), mother of pearl (1), lines of light in the dark (2). And how much of the morning is in here
    stage: f32,
    dawn: f32,
}
impl Nest {
    pub fn new() -> Nest {
        let mut d = Dice(41);
        let sparks = (0..90).map(|_| (d.ball().normalize_or(Vec3::X), d.between(0.0, 2.0 * FULL.ln()), d.roll())).collect();
        Nest { t: 0.0, inside: 0.0, now: 0.0, deep: 0, turn: [Quat::IDENTITY; 3], was: [Quat::IDENTITY; 3], dirs: [same(0), same(1), same(2)], held: [0.0; 3], line: 0.0, l: RIM, trail: VecDeque::new(), sparks, core: None, side: -1.0, bright: 1.0, me: Vec3::Z * RIM, came: None, stage: 0.0, dawn: 0.0 }
    }
}
impl Nest {
    /// How close one is to the ball in the middle that is the way out: 0 .. 1 while the logarithm of how large it looks goes from `a` to `b`.
    fn near_out(&self, a: f32, b: f32) -> f32 {
        self.core.map_or(0.0, |c| ease_in(a, b, c + self.deep as f32 * FULL.ln() - self.l.ln()))
    }
}
impl World for Nest {
    fn name(&self) -> &'static str {
        "nest"
    }
    fn start(&self) -> (Vec3, Quat) {
        (Vec3::new(1.0, 1.4, -9.2), Quat::IDENTITY)
    }
    fn arrival(&self) -> (Vec3, Quat) {
        (Vec3::ZERO, Quat::IDENTITY)
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        self.now = c.now;
        if self.t == 0.0 {
            self.turn = std::array::from_fn(|k| free(k, c.now));
        }
        self.t += dt;
        self.was = self.turn;
        // (whoever does not find out by himself is helped, slowly)
        let ax = c.axis.at.max(0.0).max(ease_in(38.0, 70.0, self.inside));
        for k in 0..3 {
            let (a, v) = spin(k);
            let hold = ease_in(0.22 + 0.24 * k as f32, 0.42 + 0.24 * k as f32, ax);
            if hold > 0.5 && self.held[k] <= 0.5 {
                c.cues.push(Cue::Note { step: [0, 3, 5][k], loud: 1.0, at: Vec3::ZERO, voice: Voice::Bell });
            }
            self.held[k] = hold;
            // on its own it turns around its own axis; held, it turns like a wheel around the common one
            let w = a * v * (1.0 - hold) + Vec3::Z * hold * [0.21, -0.16, 0.28][k];
            let mut q = Quat::from_scaled_axis(w * dt) * self.turn[k];
            if hold > 0.0 {
                let near_ = self.dirs[k].iter().map(|d| q * *d).max_by(|x, y| x.z.total_cmp(&y.z)).unwrap();
                q = Quat::IDENTITY.slerp(Quat::from_rotation_arc(near_, Vec3::Z), 1.0 - (-2.4 * hold * dt).exp()) * q;
            }
            self.turn[k] = q.normalize();
        }
        self.line = near(self.line, self.held.iter().fold(1.0, |a: f32, b| a.min(*b)), 1.5, dt);
        if c.outside {
            return;
        }
        self.inside += dt;
        // nobody could tell how deep one is if it were always the same: from within it becomes something else, twice
        let to = (ease_in(13.0, 25.0, self.inside) + ease_in(36.0, 48.0, self.inside)).max(2.0 * self.line);
        self.stage = near(self.stage, to, 1.2, dt);
        // (the closer to the way out, the more of the morning)
        self.dawn = near(self.dawn, self.near_out(-4.6, -1.0), 1.2, dt);
        let mut me = c.me.at();
        let l = me.length();
        // ---- the other one waits where the cuts will be in line. (Before anything is made larger: that will be done to it as well)
        c.guide.shine = 1.0;
        // (its lamp reaches as far as it is large: all of that at once would be seen on everything around)
        let size = 0.11 * l.max(0.5);
        let came = *self.came.get_or_insert(c.guide.size / size);
        c.guide.size = size * came.powf((-1.8 * self.inside).exp());
        let side = if me.z >= 0.0 { 1.0 } else { -1.0 };
        let to = Vec3::Z * side * l * 0.72;
        c.guide.goal = me + (to - me).clamp_length_max(l * 0.6);
        // ---- nobody can tell
        let f = if l < 3.1 { FULL } else if l > 3.1 * FULL * 1.15 { 1.0 / FULL } else { 1.0 };
        if f != 1.0 && self.inside > 0.2 {
            *c.zoom = Some(f);
            self.deep += if f > 1.0 { 1 } else { -1 };
            me *= f;
            self.trail.iter_mut().for_each(|p| p.1 *= f);
            self.sparks.iter_mut().for_each(|s| s.1 += f.ln());
        }
        self.me = me;
        self.l = me.length().max(0.5);
        for s in &mut self.sparks {
            s.1 += dt * (0.10 + 0.12 * s.2);
        }
        self.trail.push_back((self.t, me));
        while self.trail.front().is_some_and(|p| p.0 < self.t - 3.0) {
            self.trail.pop_front();
        }
        self.bright = near(self.bright, 1.0 + 0.4 * c.env[2] + 0.12 * self.line, 4.0, dt);
        if self.line > 0.9 && self.core.is_none() {
            self.side = -side;
            self.core = Some(self.l.ln() - self.deep as f32 * FULL.ln() - SHELL.ln() * 10.0);
            c.cues.push(Cue::Open(1.0));
        }
    }
    fn door(&self) -> Option<Door> {
        let wide = (self.core? + self.deep as f32 * FULL.ln()).exp();
        Some(Door { kind: 5.0, turn: if self.side > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(std::f32::consts::PI) }, wide, open: 1.0, scale: 3.0 / wide, ..Default::default() })
    }
    fn next(&self) -> Option<&'static str> {
        Some("day")
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        f.w[0] = Vec4::new(self.deep as f32 * -3.0, self.line, self.bright, self.l);
        let core = self.door().map_or(0.0, |d| d.wide);
        f.w[1] = Vec4::new(core, self.stage, self.dawn, 0.0);
        for k in 0..3 {
            f.w[4 + k] = Vec4::from_array(self.turn[k].to_array());
            f.w[8 + k] = Vec4::from_array(self.was[k].to_array());
        }
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        t[..6].copy_from_slice(&[self.deep as f32 * FULL.ln() - self.l.ln(), self.line, self.held[0], self.held[1], self.held[2], self.near_out(-3.5, 0.0)]);
        t
    }
    fn unit(&self) -> f32 {
        self.l
    }
    fn wants(&self) -> Want {
        if self.held[0] < 0.5 && self.inside > 9.0 { Want::Turn } else { Want::Nothing }
    }
    fn moment(&self) -> bool {
        self.line > 0.8
    }
    fn step(&self, s: &mut Step) {
        s.weight = 0.0;
        s.ups = 2.0;
        s.speed = 0.95 * self.l;
        s.grip = 3.5;
        s.drag = 2.4;
        s.radius = 0.05 * self.l;
    }
    fn motes(&self, out: &mut Vec<Mote>) {
        let w = 2.0 * FULL.ln();
        // (none of them comes along: they light up when one is here, and go out before one goes into the ball)
        let there = self.door().map_or(1.0, |d| ease_in(1.05, 1.9, self.l / d.wide));
        let lit = 1.2 * there * ease_in(0.2, 2.5, self.inside);
        for (d, x, s) in &self.sparks {
            // always those that are about as far away from the middle as one is oneself
            let u = x + w * ((self.l.ln() - x) / w).round();
            let edge = 1.0 - ((u - self.l.ln()) / (w * 0.5)).abs();
            let l = u.exp();
            out.push(Mote { at: *d * l, size: l * (0.006 + 0.010 * s), col: Vec3::new(1.0, 0.62, 0.25) * (lit * ease(edge * 4.0)), kind: 0.0, ..Default::default() });
        }
        // oneself, five times as large and five times as small, a little later
        if self.inside > 1.0 {
            for (k, late) in [(1, 0.35), (-1, 0.35), (-2, 0.7)] {
                let p = self.trail.iter().rev().find(|p| p.0 <= self.t - late).map_or(self.me, |p| p.1);
                let f = FULL.powi(k);
                let on = ease_in(1.0, 4.0, self.inside) * there;
                out.push(Mote { at: p * f, size: 0.16 * self.l * f, col: Vec3::new(0.60, 0.9 * on, 0.0), kind: 2.0, seed: 3.0, mood: 0.4, voice: 0.0, turn: self.t * 0.3 });
            }
        }
    }
}
