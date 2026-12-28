//! The meadow that looks back.
use super::*;
use glam::{Mat3, Vec4};

const SIDE: f32 = 160.0;
const EYES: usize = 6;

struct One {
    foot: [f32; 2],
    tall: f32,
    size: f32,
    hue: f32,
    /// how much of it has grown: 0 not yet, 1 all of it
    grown: f32,
    want: f32,
    face: Quat,
    /// upper and lower lid, how wide the petals are spread, how large the pupil is
    lids: [f32; 2],
    petals: f32,
    pupil: f32,
    joy: f32,
    /// (more of it is on its way)
    owed: f32,
    blink: f32,
    next_blink: f32,
    head: Vec3,
    look: Vec3,
    glance: f32,
    greeted: bool,
    seen: f32,
}
pub struct Meadow {
    t: f32,
    inside: f32,
    first: bool,
    eyes: Vec<One>,
    sky: f32,
    ring: Vec4,
    ring_age: f32,
    dice: Dice,
    /// how much of the pond has become water, and where the nearest one is (the land comes back every so often)
    pond: f32,
    middle: Vec3,
}
/// The shape of the land, as in the shader. (Without its breath.)
pub fn land(x: f32, z: f32) -> f32 {
    let u = std::f32::consts::TAU / SIDE;
    let (qx, qz) = (x * u, z * u);
    let mut h = 2.4 * (qx + 2.0 * qz + 0.5).sin() + 2.0 * (3.0 * qx - qz + 2.1).sin() + 1.3 * (2.0 * qx + 4.0 * qz + 4.0).sin() + 0.8 * (5.0 * qx + 3.0 * qz + 1.3).sin();
    let w = |v: f32| v - SIDE * (v / SIDE).round();
    let r = w(x).hypot(w(z));
    h = mix(0.7, h, ease_in(20.0, 46.0, r));
    h -= 5.5 * ease_in(17.5, 6.0, r) + 0.7 * ease_in(21.0, 16.0, r);
    let (bx, bz) = (w(x), w(z + 58.0));
    mix(h, 6.6, (-(bx * bx + bz * bz) / 260.0).exp())
}
fn wrap(v: Vec3) -> Vec3 {
    Vec3::new(v.x - SIDE * (v.x / SIDE).round(), v.y, v.z - SIDE * (v.z / SIDE).round())
}
fn face(d: Vec3) -> Quat {
    let z = d.normalize_or(Vec3::Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}
impl Meadow {
    pub fn new() -> Meadow {
        let spots: [([f32; 2], f32, f32, f32); EYES] = [
            ([-15.0, -31.0], 7.5, 1.9, 0.98),
            ([27.0, -17.0], 11.0, 2.5, 0.20),
            ([-36.0, 9.0], 13.5, 3.0, 0.62),
            ([33.0, 24.0], 8.5, 2.1, 0.80),
            ([-9.0, 39.0], 12.0, 2.7, 0.08),
            ([-62.0, -44.0], 9.5, 2.3, 0.42),
        ];
        let eyes = spots
            .iter()
            .map(|&(foot, tall, size, hue)| One { foot, tall, size, hue, grown: 0.0, want: 0.0, face: face(Vec3::new(0.0, 0.2, -1.0)), lids: [0.0; 2], petals: 0.0, pupil: 0.25, joy: 0.0, owed: 0.0, blink: 0.0, next_blink: 2.0, head: Vec3::new(foot[0], land(foot[0], foot[1]) + 1.0, foot[1]), look: Vec3::Z, glance: 0.0, greeted: false, seen: 0.0 })
            .collect();
        let mut eyes: Vec<One> = eyes;
        if cfg!(feature = "lab") && crate::args::flag("--grown") {
            eyes.iter_mut().for_each(|o| (o.grown, o.want, o.greeted) = (1.0, 1.0, true));
        }
        Meadow { t: 0.0, inside: 0.0, first: true, eyes, sky: 0.0, ring: Vec4::ZERO, ring_age: 9.0, dice: Dice(3), pond: 0.0, middle: Vec3::ZERO }
    }
}
impl World for Meadow {
    fn name(&self) -> &'static str {
        "meadow"
    }
    fn start(&self) -> (Vec3, Quat) {
        (Vec3::new(0.0, land(0.0, -58.0) + 1.7, -58.0), Quat::IDENTITY)
    }
    fn arrival(&self) -> (Vec3, Quat) {
        (Vec3::new(0.0, land(0.0, -58.0) + 2.2, -58.0), Quat::IDENTITY)
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        self.t += dt;
        self.first = self.inside < 0.03;
        if !c.outside {
            self.inside += dt;
        }
        let me = c.me.at();
        if let Some(p) = c.pulses.iter().rev().find(|p| p.age < 5.0) {
            self.ring = p.at.extend(p.reach());
            self.ring_age = p.age;
        } else {
            self.ring_age = 9.0;
        }
        // ---- the six
        let gaze = (c.me.ahead(), c.me.gaze);
        for (i, o) in self.eyes.iter_mut().enumerate() {
            let sway = Vec3::new((self.t * 0.5 + i as f32).sin(), 0.35 * (self.t * 0.9 + i as f32 * 2.0).sin(), (self.t * 0.37 + i as f32 * 1.7).cos()) * 0.5;
            let base = land(o.foot[0], o.foot[1]);
            o.head = Vec3::new(o.foot[0], base + 0.6 + o.tall * ease(o.grown), o.foot[1]) + sway * o.grown + Vec3::Y * 0.9 * o.joy * (self.t * 3.1).sin().max(0.0) * o.grown;
            let to = wrap(me - o.head);
            let far = to.length();
            // whoever rests their eyes on one wakes it
            let on = gaze.0.dot(-to / far.max(0.1));
            let seen = !c.outside && on > (o.size * 1.6 / far.max(1.0)).atan().cos().min(0.996) && (gaze.1.w > far - o.size * 2.5);
            o.seen = near(o.seen, seen as u32 as f32, 2.0, dt);
            if seen && far < 70.0 {
                o.want = (o.want + dt / 1.6).min(1.0);
            }
            if o.want >= 1.0 || o.grown > 0.3 {
                o.want = 1.0;
            }
            let was = o.grown;
            o.grown += (o.want - o.grown).clamp(-dt / 3.0, dt / 3.0);
            if was < 0.75 && o.grown >= 0.75 && !o.greeted {
                o.greeted = true;
                c.cues.push(Cue::Open(o.grown));
                c.cues.push(Cue::Note { step: i as i32, loud: 1.0, at: o.head, voice: Voice::Low });
            }
            // ---- what it feels: glad when looked at, very glad when sung to
            if c.pulses.iter().any(|p| p.hits(o.head, dt)) {
                o.owed = (o.owed + 0.5).min(1.0 - o.joy);
                // (whoever is just closing them goes on with it)
                o.blink = o.blink.max(1.0 - o.blink);
            }
            o.joy = near(o.joy, 0.55 * o.seen * (far < 40.0) as u32 as f32, 0.5, dt);
            swell(&mut o.joy, &mut o.owed, dt);
            o.next_blink -= dt;
            if o.next_blink < 0.0 {
                o.blink = 1.0;
                o.next_blink = self.dice.between(2.2, 7.0);
            }
            o.blink = (o.blink - dt / 0.26).max(0.0);
            o.glance -= dt;
            if o.glance < 0.0 {
                o.look = self.dice.ball() * if self.dice.roll() < 0.35 { 9.0 } else { 0.6 };
                o.glance = self.dice.between(0.7, 3.0);
            }
            let goal = face(to + o.look * (1.0 - 0.8 * o.seen));
            o.face = o.face.slerp(goal, 1.0 - (-2.6 * dt).exp());
            // lids: angles above and below the middle of the eye. The lower one comes up when it smiles
            let awake = ease_in(0.55, 1.0, o.grown);
            let shut = 1.0 - (1.0 - (2.0 * o.blink - 1.0).abs()) * (o.blink > 0.0) as u32 as f32;
            let up = mix(-0.12, 0.98 - 0.12 * o.joy, awake * shut);
            let low = mix(-0.12, -0.92 + 0.62 * o.joy, awake * shut);
            o.lids = [up, low];
            o.petals = near(o.petals, ease_in(0.35, 1.0, o.grown) * (0.72 + 0.28 * o.joy), 2.0, dt);
            o.pupil = near(o.pupil, 0.20 + 0.20 * o.joy + 0.03 * c.env[2], 4.0, dt);
        }
        let n = self.eyes.iter().filter(|o| o.greeted).count();
        self.sky = near(self.sky, (n as f32 / 5.0).min(1.0) * 1.05, 0.35, dt).min(1.0);
        if n >= 4 && !c.outside {
            if self.pond == 0.0 {
                c.cues.push(Cue::Open(1.0));
            }
            self.pond = (self.pond + dt / 7.0).min(1.0);
        }
        self.middle = Vec3::new((me.x / SIDE).round(), 0.0, (me.z / SIDE).round()) * SIDE;
        // ---- the guide shows one after the other
        if !c.outside {
            c.guide.shine = 1.0;
            let next = self.eyes.iter().filter(|o| !o.greeted).min_by(|a, b| wrap(a.head - me).length().total_cmp(&wrap(b.head - me).length()));
            c.guide.goal = match next {
                Some(o) if n < 4 => {
                    let d = wrap(o.head - me);
                    let a = me + d.clamp_length_max(17.0);
                    Vec3::new(a.x, land(a.x, a.z) + 2.6, a.z)
                }
                _ => {
                    let d = wrap(-me);
                    let d = Vec3::new(d.x, 0.0, d.z);
                    let a = me + d.clamp_length_max(17.0);
                    // it is not afraid of the water
                    if self.pond > 0.8 && d.length() < 23.0 {
                        let s = self.t * 0.6;
                        self.middle + Vec3::new(3.0 * s.cos(), -4.5, 3.0 * s.sin())
                    } else {
                        Vec3::new(a.x, land(a.x, a.z).max(0.0) + 2.4, a.z)
                    }
                }
            };
        }
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        f.w[0] = Vec4::new(self.first as u32 as f32, (self.inside > 0.0) as u32 as f32, self.sky, 1.0);
        f.w[1] = self.ring;
        f.w[2] = Vec4::new((-self.ring_age * 0.9).exp() * (self.ring_age < 5.0) as u32 as f32, self.pond, 0.0, 0.0);
        for (i, o) in self.eyes.iter().enumerate() {
            f.w[8 + i * 4] = o.head.extend(o.size * (0.3 + 0.7 * ease(o.grown)));
            f.w[9 + i * 4] = Vec4::from_array(o.face.to_array());
            f.w[10 + i * 4] = Vec4::new(o.lids[0], o.lids[1], o.petals, o.pupil);
            f.w[11 + i * 4] = Vec4::new(o.foot[0], o.foot[1], o.hue, 0.05 + 0.95 * o.grown);
            // how high its head is above the ground it stands on
            f.w[32 + i].x = o.head.y - land(o.foot[0], o.foot[1]);
        }
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        t[0] = self.eyes.iter().filter(|o| o.greeted).count() as f32;
        t[1] = self.pond;
        t[2] = self.eyes.iter().map(|o| o.joy).sum();
        t
    }
    fn step(&self, s: &mut Step) {
        s.weight = 11.0;
        s.hover = 1.7;
        s.spring = 7.0;
        s.speed = 5.6;
        s.grip = 6.0;
        s.drag = 4.5;
        s.lift = 19.0;
        s.radius = 0.4;
    }
    fn field(&self) -> bool {
        true
    }
    /// One looks at them, and they look back.
    fn moment(&self) -> bool {
        self.eyes.iter().filter(|o| o.greeted).count() > 1 && self.eyes.iter().any(|o| o.grown > 0.97 && o.seen > 0.6) || self.pond > 0.5
    }
    fn door(&self) -> Option<Door> {
        (self.pond > 0.02).then(|| Door { kind: 2.0, at: self.middle, turn: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), wide: 18.5, open: 1.0, shape: 2.0, ..Default::default() })
    }
    fn next(&self) -> Option<&'static str> {
        Some("reef")
    }
}
