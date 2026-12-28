//! The reef: four directions, of which one sees three at a time. In its hall somebody sleeps who lies across all of them.
use super::*;
use crate::game::lost::Lost;
use glam::Vec4;
use std::f32::consts::{FRAC_PI_2, PI};

const HALL: Vec3 = Vec3::new(0.0, -34.0, 74.0);
/// so far the sleeper is turned out of what one sees at first
const OFF: f32 = 1.15;
/// The way it swims once it is awake, seen from where it slept: once around the hall, up the well, and out.
/// (It ends where even its tail has left the water.)
const WAY: [[f32; 3]; 18] = [
    [-9.0, 0.0, -1.0], [0.0, 0.0, 0.0], [9.5, -0.6, 1.5], [15.0, -1.5, 9.0], [11.0, -1.6, 17.0], [-1.0, -0.8, 19.5], [-12.5, 0.8, 14.0], [-17.0, 2.6, 1.0], [-11.0, 5.0, -12.5],
    [2.0, 7.0, -17.0], [13.0, 9.0, -9.5], [13.0, 11.5, 3.0], [5.0, 15.5, 8.0], [0.5, 22.0, 4.0], [0.0, 32.0, 0.5], [0.0, 46.0, 0.0], [0.0, 62.0, 0.0], [0.0, 78.0, 0.0],
];
/// (metres of it per second, more or less: the way is measured in pieces, and they are about ten metres long)
const PIECE: f32 = 10.5;

pub struct Reef {
    t: f32,
    inside: f32,
    /// which slice of the four directions one stands in. Whoever looks back from the next place has to see the same one
    slice: Vec4,
    whale: Whale,
    dark: f32,
    /// how wide the way out is open
    out: f32,
    /// how long one has been in the hall, and how the sea turns by itself there
    here: f32,
    tide: Tide,
    /// how deep one is, the wheel, how near the hall is: for the music
    depth: f32,
    axis: f32,
    hall: f32,
    /// there are corals everywhere, and the other light does not know all of them
    lost: Lost,
}
struct Whale {
    at: Vec3,
    turn: Quat,
    /// both of them in the last picture
    was: (Vec3, Quat),
    /// how far it is turned out of the slice
    angle: f32,
    voice: f32,
    owed: f32,
    /// seconds since it woke up
    awake: Option<f32>,
    /// how long it has lain straight in front of one
    held: f32,
    /// how far it has swum, in pieces of its way
    way: f32,
    speed: f32,
    song: f32,
    verse: usize,
    /// what one has sung to it, and when it will answer
    answer: Option<(f32, i32)>,
}
fn way(u: f32) -> (Vec3, Vec3) {
    let (at, go) = whale::course(|i| Vec3::from_array(WAY[i.min(WAY.len() - 1)]), u.min(WAY.len() as f32 - 3.001));
    (HALL + at, go)
}
/// The way down through the coral. Mirrors `swim` in reef.hlsl.
fn swim(z: f32) -> Vec3 {
    Vec3::new(8.5 * (z * 0.125).sin() * ease_in(0.0, 16.0, z) * (1.0 - ease_in(40.0, 60.0, z)), mix(-6.0, -33.0, ease_in(6.0, 50.0, z)), z)
}
/// Where to fly from here to get to the hall
fn lead(me: Vec3) -> Vec3 {
    let off = me - swim(me.z.clamp(-4.0, 60.0));
    let over = Vec3::new(HALL.x - me.x, 0.0, HALL.z - me.z);
    if off.length() < 11.0 || me.z < 14.0 && me.y > -10.0 {
        // along the gorge, always a few metres ahead. (Somebody who got in between the corals beside it cannot see it from there)
        let mut z = me.z.max(-2.0);
        while z < 62.0 && (swim(z) - me).length() < 9.0 {
            z += 0.5;
        }
        swim(z)
    } else if over.length() < 13.0 || (me - HALL).length() < 34.0 {
        me + (HALL - me).clamp_length_max(9.0)
    } else {
        // over the reef, where there is light, to the well
        me + over.clamp_length_max(8.0) + Vec3::Y * (-7.0 - me.y).clamp(-6.0, 9.0)
    }
}
impl Reef {
    pub fn new() -> Reef {
        let mut r = Reef {
            t: 0.0,
            inside: 0.0,
            slice: Vec4::ZERO,
            whale: Whale { at: HALL, turn: Quat::from_rotation_y(FRAC_PI_2), was: (HALL, Quat::from_rotation_y(FRAC_PI_2)), angle: OFF, voice: 0.0, owed: 0.0, awake: None, held: 0.0, way: 0.0, speed: 0.0, song: 3.0, verse: 0, answer: None },
            dark: 0.0,
            out: 0.0,
            here: 0.0,
            tide: Tide::default(),
            depth: 0.0,
            axis: 0.0,
            hall: 0.0,
            lost: Lost::default(),
        };
        if cfg!(feature = "lab") && crate::args::flag("--awake") {
            r.whale.awake = Some(0.0);
        }
        r
    }
    fn sing(w: &mut Whale, step: i32, loud: f32, c: &mut Ctx) {
        let mouth = w.at + w.turn * Vec3::new(0.0, -0.5, 15.0);
        w.owed = 1.0 - w.voice;
        c.pulses.push(Pulse { at: mouth, age: 0.0, strong: loud, hue: sing::hue_of(step) + 0.05, speed: 15.0, wide: 1.6 });
        c.cues.push(Cue::Note { step, loud, at: mouth, voice: Voice::Low });
    }
}
impl World for Reef {
    fn name(&self) -> &'static str {
        "reef"
    }
    fn start(&self) -> (Vec3, Quat) {
        (Vec3::new(0.0, -3.0, 0.0), Quat::from_rotation_x(0.35))
    }
    fn arrival(&self) -> (Vec3, Quat) {
        // out of the surface, downwards
        (Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2))
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        self.t += dt;
        self.whale.was = (self.whale.at, self.whale.turn);
        if c.outside {
            return;
        }
        self.inside += dt;
        self.slice = c.me.ext[0];
        let me = c.me.at();
        let w = &mut self.whale;
        w.voice = near(w.voice, 0.0, 0.9, dt);
        swell(&mut w.voice, &mut w.owed, dt);
        let near_it = (me - HALL).length();
        (self.depth, self.axis, self.hall) = (-me.y, c.axis.at, 1.0 - ease_in(26.0, 64.0, near_it));
        // ---- whoever sings to it is answered, two octaves lower and after a while
        if let Some(s) = c.sung
            && (me - w.at).length() < 60.0
        {
            w.answer = Some((c.now + 1.3, s));
        }
        if let Some((t, s)) = w.answer
            && c.now > t
        {
            w.answer = None;
            Reef::sing(w, s, 0.9, c);
        }
        c.guide.shine = 1.0;
        // (there is so much light in the gorge that a small one would get lost in it)
        c.guide.wide = mix(1.10, 0.75, self.hall);
        match &mut w.awake {
            None => {
                // it is turned out of our slice, and the wheel turns us towards it. Asleep, it breathes
                let off = OFF - c.axis.at + 0.03 * (self.t * 0.5).sin();
                w.angle = off - PI * (off / PI).round();
                self.here += if near_it < 40.0 { dt } else { 0.0 };
                // in its hall everything turns by itself, so slowly that it could be the sea: it grows together out of pieces
                let to = OFF + PI * ((c.axis.want - OFF) / PI).round();
                self.tide.tick(c, to, if self.here > 3.0 { 0.032 } else { 0.0 }, if self.here > 32.0 { 8.0 } else { 20.0 });
                w.held = if w.angle.abs() < 0.13 && near_it < 46.0 { w.held + dt } else { 0.0 };
                if w.held > 0.9 {
                    w.awake = Some(0.0);
                    c.cues.push(Cue::Open(1.0));
                    Reef::sing(w, 0, 1.0, c);
                }
                c.guide.goal = if near_it > 24.0 {
                    lead(me)
                } else {
                    // it flies along where the body would be, from what one sees of it to where the head must lie
                    let k = 0.5 + 0.5 * (self.t * 0.45).sin();
                    HALL + Vec3::new(mix(3.0, 15.0, k), 4.5 + (self.t * 1.1).sin(), -4.6)
                };
            }
            Some(t) => {
                *t += dt;
                let t = *t;
                w.angle = near(w.angle, 0.0, 1.3, dt);
                // it takes its time, and it does not leave anybody behind
                let far = (me - w.at).length();
                let want = ease_in(1.5, 7.0, t) * mix(6.4, 2.2, ease_in(34.0, 60.0, far)) * mix(1.0, 1.5, ease_in(11.5, 13.5, w.way));
                w.speed = near(w.speed, want, 0.6, dt);
                let last = (WAY.len() - 3) as f32;
                w.way = (w.way + w.speed / PIECE * dt).min(last);
                let (p, go) = way(w.way);
                w.at = p;
                let turn = whale::heading(go, way(w.way + 0.25).1);
                w.turn = w.turn.slerp(turn, 1.0 - (-1.4 * ease_in(0.5, 6.0, t) * dt).exp());
                // ---- its song
                w.song -= dt;
                if w.song < 0.0 && w.way < last - 2.0 {
                    let tune = [0, 4, 2, 5, 3, 7, 4, 9];
                    let s = tune[w.verse % tune.len()];
                    w.verse += 1;
                    w.song = 3.4;
                    Reef::sing(w, s, 0.85, c);
                }
                self.dark = ease_in(4.5, 11.5, w.way);
                let head = w.at + w.turn * (Vec3::Z * 18.0);
                if head.y > -1.0 {
                    if self.out == 0.0 {
                        c.cues.push(Cue::Open(1.0));
                        c.pulses.push(Pulse { at: Vec3::new(head.x, -0.5, head.z), age: 0.0, strong: 1.3, hue: 0.62, speed: 13.0, wide: 2.0 });
                    }
                    self.out = (self.out + dt / 3.5).min(1.0);
                }
                c.guide.goal = if self.out > 0.0 {
                    let d = Vec3::new(HALL.x, 0.0, HALL.z) - me;
                    me + d.clamp_length_max(8.0).with_y((d.y).clamp(-6.0, 6.0) - 0.8)
                } else {
                    w.at + w.turn * Vec3::new(3.0 * (self.t * 0.6).sin(), 3.6, 19.0 + 2.0 * (self.t * 0.37).sin())
                };
            }
        }
        // (it knows its way in the gorge and over the reef)
        if let Some(p) = self.lost.tick(dt, me, c.hands.wish.length() > 0.1 && c.guide.at.distance(me) > 8.0, |p| p.y > -9.0 || p.distance(swim(p.z.clamp(-4.0, 60.0))) < 9.0) {
            c.guide.goal = p;
        }
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        f.w[0] = self.slice;
        f.w[1] = Vec4::new(self.whale.awake.unwrap_or(0.0).min(30.0), self.dark, 0.0, 0.0);
        let w = &self.whale;
        let there = w.way < (WAY.len() - 3) as f32 - 0.01;
        f.w[4] = w.at.extend(0.0);
        f.w[5] = Vec4::from_array(w.turn.to_array());
        f.w[6] = Vec4::new(w.angle, there as u32 as f32, w.voice, 0.42);
        f.w[7] = HALL.extend(31.0);
        f.w[8] = w.was.0.extend(0.0);
        f.w[9] = Vec4::from_array(w.was.1.to_array());
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        let seen = 1.0 - ease_in(0.08, 0.75, self.whale.angle.abs());
        t[..7].copy_from_slice(&[self.depth, self.axis, seen, self.whale.awake.map_or(0.0, |t| ease(t / 2.0)), self.dark, self.hall, self.out]);
        t
    }
    fn step(&self, s: &mut Step) {
        s.weight = 0.0;
        s.speed = 7.0;
        s.grip = 1.8;
        s.drag = 0.9;
        s.radius = 0.6;
        s.right = 2.5;
    }
    fn wants(&self) -> Want {
        if self.whale.awake.is_none() && (self.here > 4.0 || self.inside > 9.0) { Want::Turn } else { Want::Nothing }
    }
    fn moment(&self) -> bool {
        self.whale.way > 2.0
    }
    fn door(&self) -> Option<Door> {
        (self.out > 0.0).then(|| Door { kind: 2.0, at: Vec3::new(HALL.x, 0.0, HALL.z), turn: Quat::from_rotation_x(-FRAC_PI_2), wide: 13.0, open: ease(self.out), shape: 2.0, ..Default::default() })
    }
    fn next(&self) -> Option<&'static str> {
        Some("city")
    }
}
