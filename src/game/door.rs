//! Openings between places. One sees through them, and walks through them without anything giving it away.
use glam::{Mat3, Quat, Vec3, Vec4};

/// From the numbers of one place into those of another.
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub rot: Quat,
    pub scale: f32,
    pub shift: Vec3,
    /// everything is turned inside out along this direction first (for mouths)
    pub flip: Option<Vec3>,
}
impl Default for Gate {
    fn default() -> Gate {
        Gate { rot: Quat::IDENTITY, scale: 1.0, shift: Vec3::ZERO, flip: None }
    }
}
fn mirror(v: Vec3, m: Vec3) -> Vec3 {
    v - 2.0 * v.dot(m) * m
}
impl Gate {
    /// What is at `a`, looking along `ra`, will be at `b`, looking along `rb`.
    pub fn between(a: Vec3, ra: Quat, b: Vec3, rb: Quat, scale: f32) -> Gate {
        let rot = (rb * ra.inverse()).normalize();
        Gate { rot, scale, shift: b - rot * (a * scale), flip: None }
    }
    /// The way through an opening into the place whose guests arrive at `at`.
    pub fn through(d: &Door, at: Vec3, turn: Quat) -> Gate {
        let mut g = Gate::between(d.at, d.turn, at, turn, d.scale);
        if d.kind > 4.5 {
            g.flip = Some(d.turn * Vec3::Z);
            g.shift = at - g.dir(d.at) * g.scale;
        }
        g
    }
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.dir(p) * self.scale + self.shift
    }
    pub fn dir(&self, d: Vec3) -> Vec3 {
        self.rot * self.flip.map_or(d, |m| mirror(d, m))
    }
    pub fn turn(&self, q: Quat) -> Quat {
        (self.rot * q).normalize()
    }
    pub fn inverse(&self) -> Gate {
        let mut g = Gate { rot: self.rot.inverse(), scale: 1.0 / self.scale, shift: Vec3::ZERO, flip: self.flip.map(|m| self.rot * m) };
        g.shift = -g.dir(self.shift) * g.scale;
        g
    }
    /// The same one, when everything on this side is `f` times as large as before.
    pub fn grown(&self, f: f32) -> Gate {
        Gate { scale: self.scale / f, ..*self }
    }
    pub fn rows(&self) -> [Vec4; 4] {
        let m = Mat3::from_cols(self.dir(Vec3::X), self.dir(Vec3::Y), self.dir(Vec3::Z)) * self.scale;
        [m.row(0).extend(self.shift.x), m.row(1).extend(self.shift.y), m.row(2).extend(self.shift.z), Vec4::new(self.scale, 0.0, 0.0, 0.0)]
    }
    /// Something goes through at `p`: where it comes out, and how it is turned. For a mouth that depends on the spot.
    pub fn carry(&self, d: &Door, p: Vec3) -> (Vec3, Quat) {
        if d.kind < 4.5 {
            return (self.point(p), self.rot);
        }
        let e = p - d.at;
        let n = e.normalize_or(Vec3::Y);
        let f = |v: Vec3| self.dir(mirror(v, n));
        (self.point(d.at + n * (2.0 * d.wide - e.length()).max(d.wide * 0.2)), Quat::from_mat3(&Mat3::from_cols(f(Vec3::X), f(Vec3::Y), f(Vec3::Z))).normalize())
    }
}
impl Gate {
    /// The same spot as whoever is at `eye` sees it when they go through now: still in the same direction, and as far away.
    pub fn seen(&self, d: &Door, eye: Vec3, p: Vec3) -> Vec3 {
        let (at, turn) = self.carry(d, eye);
        at + turn * (p - eye) * self.scale
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Door {
    /// 1 an opening in a plane, 2 the surface of water, 3 a ball one goes into, 4 the ball one is in, 5 a mouth: a ball that is in two places, 6 none at all: from one picture to the next
    pub kind: f32,
    pub at: Vec3,
    /// z leads out of this place
    pub turn: Quat,
    /// half its width
    pub wide: f32,
    /// 0 shut .. 1
    pub open: f32,
    /// there is nothing of this place behind it: whoever is there is through already
    pub end: bool,
    /// 0 an eye that opens, 1 a window, 2 round
    pub shape: f32,
    pub more: [f32; 3],
    /// so many times as large is everything on the other side
    pub scale: f32,
}
impl Default for Door {
    fn default() -> Door {
        Door { kind: 1.0, at: Vec3::ZERO, turn: Quat::IDENTITY, wide: 2.0, open: 0.0, end: true, shape: 0.0, more: [0.0; 3], scale: 1.0 }
    }
}
impl Door {
    pub fn raw(&self) -> [Vec4; 4] {
        [
            Vec4::new(self.kind, self.wide, self.open, self.end as u32 as f32),
            self.at.extend(0.0),
            Vec4::from_array(self.turn.to_array()),
            Vec4::new(self.shape, self.more[0], self.more[1], self.more[2]),
        ]
    }
    /// How far through it one is: above zero is behind it.
    pub fn beyond(&self, p: Vec3) -> f32 {
        if self.kind > 3.5 && self.kind < 4.5 {
            return (p - self.at).length() - self.wide;
        }
        if self.kind > 2.5 {
            return self.wide - (p - self.at).length();
        }
        let q = self.turn.inverse() * (p - self.at);
        let side = if self.shape > 1.5 { q.truncate().length() } else { q.x.abs().max(q.y.abs()) } - self.wide;
        // (whoever stands lower than a pond, but beside it, is not in it. Nor is whoever walks around a window)
        if side > 1.0 { -q.z.abs().max(side) } else { q.z }
    }
    /// The same opening seen from the other side.
    pub fn other_side(&self, g: &Gate) -> Door {
        let kind = if self.kind > 2.5 && self.kind < 4.5 { 7.0 - self.kind } else { self.kind };
        Door { kind, at: g.point(self.at), turn: (g.rot * self.turn * Quat::from_rotation_y(std::f32::consts::PI)).normalize(), wide: self.wide * g.scale, end: false, ..*self }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Whoever goes into a mouth comes out of the other ball at the same spot, moving away from it, and nothing is mirrored.
    #[test]
    fn mouths() {
        let d = Door { kind: 5.0, at: Vec3::new(3.0, 1.0, -2.0), turn: Quat::from_rotation_y(0.4), wide: 2.0, scale: 1.5, ..Default::default() };
        let (at, turn) = (Vec3::new(10.0, 20.0, 30.0), Quat::from_rotation_x(0.8));
        let g = Gate::through(&d, at, turn);
        for v in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.3, -0.8, 0.5), Vec3::new(0.0, 0.1, -1.0)] {
            let n = v.normalize();
            let (p, q) = g.carry(&d, d.at + n * 2.0);
            assert!(((p - at).length() - 3.0).abs() < 1e-4);
            assert!((q * -n).dot((p - at).normalize()) > 0.9999);
            let back = d.other_side(&g);
            let (o, r) = g.inverse().carry(&back, p);
            assert!((o - (d.at + n * 2.0)).length() < 1e-3 && (r * q).dot(Quat::IDENTITY).abs() > 0.9999);
        }
        // straight in: straight on
        let ahead = d.turn * Vec3::Z;
        let (_, q) = g.carry(&d, d.at - ahead * 2.0);
        assert!((q * ahead - turn * Vec3::Z).length() < 1e-4);
        // whatever goes in with one stays where one sees it, only that everything is so many times as large
        let (eye, p) = (d.at + Vec3::new(1.6, 0.0, 1.2), d.at + Vec3::new(0.4, 0.5, 0.1));
        let ((e, q), s) = (g.carry(&d, eye), g.seen(&d, eye, p));
        assert!((q.inverse() * (s - e) - (p - eye) * 1.5).length() < 1e-4);
    }
    #[test]
    fn there_and_back() {
        let g = Gate::between(Vec3::new(1.0, 2.0, 3.0), Quat::from_rotation_y(0.7), Vec3::new(-4.0, 0.5, 9.0), Quat::from_rotation_x(1.1), 2.5);
        assert!((g.point(Vec3::new(1.0, 2.0, 3.0)) - Vec3::new(-4.0, 0.5, 9.0)).length() < 1e-4);
        let p = Vec3::new(3.0, -7.0, 0.3);
        assert!((g.inverse().point(g.point(p)) - p).length() < 1e-4);
        let r = g.rows();
        let q = g.point(p);
        assert!((r[0].dot(p.extend(1.0)) - q.x).abs() < 1e-4 && (r[2].dot(p.extend(1.0)) - q.z).abs() < 1e-4);
    }
}
