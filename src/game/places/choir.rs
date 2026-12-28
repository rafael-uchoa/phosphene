//! The choir: the sphere of four-dimensional space, and 120 rooms of light in it.
use super::*;
use glam::Vec4;

/// So many metres is 1 on the map. As in the shader.
const WIDE: f32 = 12.0;

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    Vec4::from((a.w * b.truncate() + b.w * a.truncate() + a.truncate().cross(b.truncate()), a.w * b.w - a.truncate().dot(b.truncate())))
}
fn conj(a: Vec4) -> Vec4 {
    Vec4::new(-a.x, -a.y, -a.z, a.w)
}
fn turn(axis: Vec3, a: f32) -> Vec4 {
    let (s, c) = a.sin_cos();
    (axis * s).extend(c)
}
/// The middles of all rooms.
fn rooms() -> Vec<Vec4> {
    let c5 = (std::f32::consts::PI / 5.0).cos();
    let n = [Vec4::X, Vec4::new(-c5, -0.5, -0.288_675_13, 0.110_264_09), Vec4::Y, Vec4::new(0.0, -0.5, 0.866_025_4, 0.0)];
    let mut v = vec![Vec4::new(0.0, 0.0, 0.356_822_1, 0.934_172_4)];
    let mut i = 0;
    while i < v.len() {
        for m in n {
            let q = (v[i] - 2.0 * v[i].dot(m) * m).normalize();
            if !v.iter().any(|w| w.distance_squared(q) < 1e-4) {
                v.push(q);
            }
        }
        i += 1;
    }
    v
}
pub struct Choir {
    t: f32,
    inside: f32,
    /// which way the rings flow, seen from the crystal
    along: Vec3,
    /// the directions by which the rings are told apart
    tell: [Vec3; 6],
    flow: f32,
    tumble: Vec4,
    /// from here into the crystal: q -> a q b
    a: Vec4,
    b: Vec4,
    was: (Vec4, Vec4),
    loud: [f32; 12],
    /// how far they have opened up to each other, 0..1
    open: f32,
    /// how far all of it has drawn together, 0..1, and how long it has been over
    go: f32,
    over: f32,
    point: Vec3,
    small: [f32; 2],
    flash: f32,
    me: Vec3,
    turn: Quat,
}
impl Choir {
    pub fn new() -> Choir {
        let rooms = rooms();
        // what moves one room to the next one in its ring: a tenth of a turn
        let g0 = conj(rooms[0]);
        let step = rooms.iter().map(|r| mul(*r, g0)).filter(|q| (q.w - 0.809_017).abs() < 1e-3).max_by(|a, b| a.z.total_cmp(&b.z)).unwrap();
        let along = step.truncate().normalize();
        let seen = |g: Vec4| mul(mul(conj(g), along.extend(0.0)), g).truncate();
        let mut tell: Vec<Vec3> = vec![];
        for r in &rooms {
            let h = seen(*r);
            if !tell.iter().any(|t| t.dot(h).abs() > 0.99) {
                tell.push(h);
            }
        }
        let tell: [Vec3; 6] = std::array::from_fn(|i| tell[i]);
        let one = Vec4::W;
        Choir { t: 0.0, inside: 0.0, along, tell, flow: 0.0, tumble: one, a: one, b: one, was: (one, one), loud: [0.0; 12], open: 0.0, go: 0.0, over: 0.0, point: Vec3::ZERO, small: [0.0; 2], flash: 0.0, me: Vec3::ZERO, turn: Quat::IDENTITY }
    }
    fn rows(a: Vec4, b: Vec4) -> [Vec4; 4] {
        let c = [Vec4::X, Vec4::Y, Vec4::Z, Vec4::W].map(|e| mul(mul(a, e), b));
        std::array::from_fn(|r| Vec4::new(c[0][r], c[1][r], c[2][r], c[3][r]))
    }
}
impl World for Choir {
    fn name(&self) -> &'static str {
        "choir"
    }
    fn start(&self) -> (Vec3, Quat) {
        (Vec3::new(0.0, 0.0, -40.0), Quat::IDENTITY)
    }
    fn arrival(&self) -> (Vec3, Quat) {
        (Vec3::new(0.0, 0.0, -62.0), Quat::IDENTITY)
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        self.t += dt;
        self.was = (self.a, self.b);
        self.flow += dt * ((0.10 + 0.10 * c.env[0]) * (1.0 + self.open) + 1.6 * self.go * self.go) + c.axis.speed * dt * 0.9;
        let ax = Vec3::new((self.t * 0.07).sin(), (self.t * 0.05).cos(), 0.3).normalize();
        self.tumble = mul(turn(ax, dt * 0.035), self.tumble).normalize();
        // the rings flow along the line of sight of whoever arrives
        let s = Quat::from_rotation_arc(Vec3::Z, self.along);
        let s = Vec4::new(s.x, s.y, s.z, s.w);
        self.a = mul(turn(self.along, self.flow), s).normalize();
        self.b = mul(self.tumble, conj(s)).normalize();
        if self.t <= dt * 1.5 {
            self.was = (self.a, self.b);
        }
        // (they light up at once and fade slowly: light that followed every single note would flicker)
        let glow = |l: f32, to: f32| near(l, to, if to > l { 7.0 } else { 1.6 }, dt);
        for (k, l) in self.loud.iter_mut().enumerate() {
            *l = glow(*l, c.env[k]);
        }
        if c.outside {
            return;
        }
        self.inside += dt;
        self.me = c.me.at();
        self.turn = c.me.rot;
        // ---- first everybody has a room. Then the walls open, and at last they hold hands. It happens to whoever lets it happen:
        // sooner when one is still, sooner when one sings, but it always happens
        let r = self.me.length() / WIDE;
        if self.inside > 5.0 && self.open < 1.0 {
            let was = self.open;
            self.open += dt / 85.0 * ease_in(3.4, 1.6, r) * (1.0 + 3.0 * c.still) + if c.sung.is_some() { 0.03 } else { 0.0 };
            for (k, at) in [0.25, 0.60, 0.999].into_iter().enumerate() {
                if was < at && self.open >= at {
                    c.cues.push(Cue::Open(0.4 + 0.3 * k as f32));
                }
            }
        }
        self.flash = glow(self.flash, c.env[4]);
        let ahead = self.me + c.me.ahead() * 8.0;
        c.guide.shine = 1.0 - ease_in(0.25, 0.6, self.go);
        c.guide.goal = self.me * 0.4 + c.me.ahead() * 6.0;
        self.small[1] = self.small[0];
        if self.open >= 1.0 {
            // ---- and then all of them are one
            self.point = if self.go == 0.0 { ahead } else { near3(self.point, ahead, 0.7, dt) };
            self.go = (self.go + dt / 12.0).min(1.0);
            let s = ((self.go - 0.30) / 0.70).max(0.0);
            self.small[0] = 9.5 * s * s * (1.6 - 0.6 * s);
            if self.go >= 1.0 {
                self.over += dt;
            }
        }
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        let now = Self::rows(self.a, self.b);
        f.w[..4].copy_from_slice(&now);
        // into the last picture: out of the crystal by the old way
        let (a, b) = (mul(conj(self.was.0), self.a), mul(self.b, conj(self.was.1)));
        f.w[4..8].copy_from_slice(&Self::rows(a, b));
        f.w[8] = self.point.extend(self.small[0]);
        // (when they become one there is no glass left between them: all windows open as far as they can)
        let (rooms, hands) = ((1.0 - 0.8 * ease_in(0.62, 0.92, self.open)) * ease_in(0.45, 0.0, self.go), ease_in(0.55, 0.88, self.open));
        let turn = ease_in(0.35, 0.62, self.open) * (1.0 - ease_in(0.8, 1.0, self.open)) * self.flash;
        f.w[9] = Vec4::new(hands, turn, turn * 0.6, rooms);
        let joy = ease_in(0.0, 0.30, self.go) * ease_in(1.0, 0.72, self.go);
        // (the glow of the rooms goes before the lines do: from outside one would see where each of them ends)
        let gas = (1.0 + 1.5 * self.open + 7.0 * joy) * ease_in(0.76, 0.58, self.go);
        f.w[10] = Vec4::new(0.0, 1.0 + 0.8 * self.open + 4.0 * joy, gas, 0.95 + 0.0012 * self.t);
        f.w[11] = self.along.extend(ease_in(0.22, 0.58, self.open) + 1.6 * ease_in(0.0, 0.45, self.go));
        f.w[22] = Vec4::new(self.small[1], self.open, self.go, 0.0);
        for k in 0..3 {
            f.w[12 + k] = Vec4::from_slice(&self.loud[k * 4..k * 4 + 4]);
        }
        for k in 0..6 {
            f.w[16 + k] = self.tell[k].extend(0.0);
        }
        // ---- a voice goes around the whole world and comes back: how far it is, as an angle, and what the shader can compare with it
        for i in 0..8 {
            use std::f32::consts::PI;
            let (mut front, mut steep) = (-9.0, 9.0);
            if f.pulse[i].w >= 0.0 {
                let a = f.pulse[i].truncate() / WIDE;
                let at = PI - (PI - f.pulse[i].w * 1.25).abs();
                f.w[24 + i] = (a * 2.0).extend(a.length_squared() - 1.0) / (1.0 + a.length_squared());
                (front, steep) = (at.cos(), 1.0 / at.sin().max(0.14));
            }
            f.w[32 + i / 4][i % 4] = front;
            f.w[34 + i / 4][i % 4] = steep;
        }
    }
    fn motes(&self, out: &mut Vec<Mote>) {
        // what is left of all of them
        let on = ease_in(0.80, 0.98, self.go);
        if on > 0.0 {
            out.push(Mote { at: self.point, size: 0.35, col: Vec3::new(1.0, 0.86, 0.66) * on * 2.0, kind: 1.0, ..Default::default() });
        }
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        t[..4].copy_from_slice(&[self.open, self.go, self.over, self.me.length() / WIDE]);
        t
    }
    fn next(&self) -> Option<&'static str> {
        Some("line")
    }
    fn door(&self) -> Option<Door> {
        (self.over > 2.4).then(|| Door { kind: 6.0, at: self.point, turn: self.turn, open: 1.0, ..Default::default() })
    }
    fn unit(&self) -> f32 {
        9.0
    }
    fn moment(&self) -> bool {
        self.open > 0.9
    }
    fn step(&self, s: &mut Step) {
        s.weight = 0.0;
        s.ups = 2.0;
        s.speed = 9.0 * (1.0 - ease_in(0.0, 0.3, self.go));
        s.grip = 3.0;
        s.drag = 1.6;
        s.radius = 0.3;
    }
}
