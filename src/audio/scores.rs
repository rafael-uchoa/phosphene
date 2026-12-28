//! The music, place by place.
//!
//! All of it is one long way home. Every place has its own ground tone, and from one to the next it falls a fifth, or slips into the
//! key next door: D, G, E minor, A, F sharp minor, B, E, A, D. All intervals are pure (ratios of small numbers), and so the circle
//! does not close: whoever comes back to the beginning is a little lower than before. It is a spiral, and one can hear it.
use super::dsp::*;
use super::space::*;
use super::stage::*;
use super::voice::*;
use super::wave::*;
use crate::game::Voice;
use glam::Vec3;

/// The first D, in hertz, and by how much it has sunk after one time round: two commas.
pub const D: f32 = 73.416;
pub const ROUND: f32 = 6400.0 / 6561.0;
/// Do, mi, la, mi, and do again: it is everywhere.
pub use crate::game::MOTIF;
const OVER: [f32; 5] = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 7.0 / 4.0];
const GLAD: [f32; 5] = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 5.0 / 3.0];
const DEEP: [f32; 5] = [1.0, 6.0 / 5.0, 4.0 / 3.0, 3.0 / 2.0, 9.0 / 5.0];

pub fn make(place: u8, d: f32) -> Box<dyn Score> {
    match place {
        0 => Box::new(Grey::new(d, false)),
        1 => Box::new(Meadow::new(d * 4.0 / 3.0)),
        2 => Box::new(Reef::new(d * 10.0 / 9.0)),
        3 => Box::new(City::new(d * 40.0 / 27.0)),
        4 => Box::new(Rooms::new(d * 100.0 / 81.0)),
        5 => Box::new(Nest::new(d * 400.0 / 243.0)),
        6 => Box::new(Day::new(d * 800.0 / 729.0)),
        7 => Box::new(Choir::new(d * 3200.0 / 2187.0)),
        8 => Box::new(Line::new(d * ROUND)),
        _ => Box::new(Grey::new(d * ROUND, true)),
    }
}
fn head(x: f32, y: f32, z: f32) -> Where {
    Where::Head(Vec3::new(x, y, z))
}

// ------------------------------------------------------------------------------------------------------------------ the first dark
/// The hum in one's own ears, and what is in it: one tone, and all its overtones, one after the other.
/// told: 0 depth, 1 how far along, 2 how far the eye is open, 3 seconds, 4 how it ends
pub struct Grey {
    d: f32,
    again: bool,
    t: f32,
    clock: Clock,
    hum: [Pink; 2],
    dull: [Svf; 2],
    drone: [Pad; 5],
    over: Vec<Pad>,
    sway: [f32; 9],
    end: Held,
    deep: f32,
    k: i64,
    /// the little tune: which note comes next, and when
    note: usize,
    wait: f32,
    bye: f32,
}
impl Grey {
    fn new(d: f32, again: bool) -> Grey {
        let p = |t, r: f32, s, pan, wet| Pad::new(t, d * r, s).at(pan, wet);
        let mut end = Held::new(Tone::Ah, 6, 900, 2.5, 5000.0, 1.0);
        end.chord([2.0, 3.0, 4.0, 5.0, 6.0, 9.0].into_iter().map(|r| r * d));
        end.loud = 0.0;
        Grey {
            d,
            again,
            t: 0.0,
            clock: Clock::default(),
            hum: [Pink::new(11), Pink::new(29)],
            dull: Default::default(),
            drone: [p(Tone::Hollow, 1.0, 1, 0.0, 0.3), p(Tone::Warm, 1.5, 2, -0.35, 0.6), p(Tone::Warm, 2.0, 3, 0.35, 0.6), p(Tone::Oo, 3.0, 4, -0.5, 0.9), p(Tone::Oo, 4.0, 5, 0.5, 0.9)],
            over: [4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0, 14.0].iter().enumerate().map(|(i, r)| p(Tone::Glass, *r, 20 + i as u32, if i % 2 == 0 { -0.7 } else { 0.7 }, 1.2)).collect(),
            sway: std::array::from_fn(|i| i as f32 * 0.271),
            end,
            deep: 0.0,
            k: 0,
            note: 0,
            wait: 7.5,
            bye: 0.0,
        }
    }
}
impl Score for Grey {
    fn hall(&self) -> Hall {
        Hall { size: 1.1, long: 6.5, low: 1.15, dull: 3800.0, climb: 0.10, loud: 1.0 }
    }
    fn tune(&self, step: i32) -> f32 {
        self.d * 2.0 * five(&OVER, step)
    }
    fn pulse(&self) -> f32 {
        30.0
    }
    fn air(&self) -> (f32, f32) {
        (0.35, 0.4)
    }
    /// The eye opens a little further: a little more of the one tone that everything is made of.
    fn open(&mut self, s: &mut Stage, much: f32) {
        let from = if much > 0.9 { 4 } else if much > 0.6 { 3 } else { 2 };
        for k in 0..4 {
            s.put(Kind::Glass, self.d * [2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 9.0, 10.0][from + k], 0.10 + 0.05 * much, Stage::sky(k as i64 + 60, 0.4, 3.0), 1.7, 0.19 * k as f32);
        }
        s.put(Kind::Gong, self.d * 2.0, 0.16 * much, head(0.0, 0.0, 1.0), 1.5, 0.0);
    }
    fn enter(&mut self, s: &mut Stage) {
        s.put(Kind::Gong, self.d * 2.0, 0.16, head(0.0, 0.0, 1.0), 1.5, 0.0);
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        self.t += STEP;
        self.clock.go(STEP * 0.5);
        let (deep, along, open) = (t[0], t[1], t[2]);
        let on = ease(0.5, 7.0, self.t);
        // ---- it stays behind when one turns one's head: that is the moment the space opens
        if deep > 0.02 && self.deep <= 0.02 {
            s.put(Kind::Gong, self.d * 2.0, 0.45, head(0.0, 0.0, 1.0), 1.5, 0.0);
            for (i, r) in [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0].into_iter().enumerate() {
                s.put(Kind::Glass, self.d * r, 0.17, Stage::sky(i as i64 + 40, 0.5, 4.0), 1.6, 0.26 * i as f32 + 0.02 * (i * i) as f32);
            }
        }
        self.deep = deep;
        // ---- blood in the ears
        let c = Cut::new(260.0 + 160.0 * sin1(self.t * 0.031), 0.7);
        let l = on * mix(0.075, 0.030, deep);
        for i in 0..BLOCK {
            for e in 0..2 {
                let v = self.dull[e].low(&c, self.hum[e].next()) * l;
                s.dry[i][e] += v;
            }
        }
        if let Some(k) = self.clock.on(1.0) {
            s.blip(Blip::sigh(self.d, 0.42 * on));
            s.env[0] = 1.0;
            self.k = k;
        }
        // ---- skins come out of the middle, and some of them ring
        if let Some(k) = self.clock.on(4.0)
            && deep > 0.4
        {
            let m = k.rem_euclid(16);
            let play = [true, false, false, true, false, false, true, false, false, true, false, true, false, false, true, false][m as usize];
            if play && s.dice.roll() < 0.35 + 0.65 * along {
                let step = [0, 4, 2, 5, 3, 7, 4, 9, 2, 5, 7, 6][(k / 3).rem_euclid(12) as usize];
                let l = s.dice.between(0.05, 0.13);
                s.put(Kind::Glass, self.tune(step) * 2.0, l, Stage::sky(k, 0.8, 5.0), 1.5, 0.0);
                s.env[1 + (k % 3) as usize] = 0.9;
            }
        }
        // ---- the last time it is oneself who hums the little tune, for somebody who is not there yet
        let bye = t[4];
        if self.again {
            self.wait -= STEP;
            if self.wait < 0.0 {
                let i = self.note;
                self.note += 1;
                // (when the eyes close, once more, and without its end: somebody else will know how it goes on)
                let last = if bye > 0.0 { 4 } else { 5 };
                if i < last {
                    let slow = if bye > 0.0 { 1.25 } else { 0.95 };
                    let l = if bye > 0.0 { 0.15 } else { 0.19 } * [1.0, 0.86, 0.95, 0.80, 0.90][i];
                    let hz = self.tune(MOTIF[i]) * 2.0;
                    s.put(Kind::Felt, hz, l, head(0.15, -0.1, 1.0), 1.1, 0.0);
                    s.put(Kind::Glass, hz * 2.0, l * 0.12, Stage::sky(i as i64 + 90, 0.6, 5.0), 1.8, 0.03);
                    s.env[1 + i % 3] = 0.9;
                    self.wait = slow * [1.0, 1.0, 1.5, 1.0, 1.0][i];
                } else {
                    self.note = 0;
                    self.wait = if bye > 0.0 { 1e9 } else { s.dice.between(9.5, 14.0) };
                }
            }
            if bye > 0.0 && self.bye <= 0.0 {
                (self.note, self.wait) = (0, 2.2);
            }
            self.bye = bye;
        }
        // (and what was held is let go, one after the other, until only the ground is left)
        let less = |a: f32, b: f32| 1.0 - ease(a, b, bye);
        // ---- the tone, and more and more of what is in it
        let breath = 0.85 + 0.15 * sin1(self.t * 0.083);
        for (i, l) in [0.40, 0.17 * mix(0.3, 1.0, deep), 0.20 * deep, 0.13 * ease(0.15, 0.4, along), 0.10 * ease(0.35, 0.7, along)].into_iter().enumerate() {
            self.drone[i].loud = l * on * breath * [less(10.0, 22.0) * 0.7 + 0.3, less(8.0, 14.0), less(7.0, 13.0), less(5.0, 10.0), less(4.0, 8.0)][i];
            self.drone[i].open = 900.0 + 2600.0 * deep;
            self.drone[i].play(w, &mut s.dry, &mut s.wet);
        }
        for (i, p) in self.over.iter_mut().enumerate() {
            self.sway[i] = (self.sway[i] + STEP * (0.027 + 0.0071 * i as f32)).fract();
            let up = sin1(self.sway[i]).max(0.0);
            let there = if self.again { 1.0 } else { ease(0.0, 0.12, along + 0.14 - i as f32 * 0.085) };
            p.loud = if self.again { 0.047 } else { 0.085 } * up * up * there * deep * (1.0 - 0.05 * i as f32) * less(2.0, 8.0);
            p.play(w, &mut s.dry, &mut s.wet);
        }
        self.end.loud = (0.30 * ease(0.05, 1.0, open) + if self.again { 0.08 * deep + 0.22 * ease(0.0, 3.0, bye) } else { 0.0 }) * less(5.5, 13.0);
        self.end.play(w, s);
    }
}

// --------------------------------------------------------------------------------------------------------------------- the meadow
/// told: 0 how many are awake, 1 the pond, 2 joy
pub struct Meadow {
    g: f32,
    t: f32,
    clock: Clock,
    pads: Held,
    folk: Held,
    root: f32,
    chord: usize,
    last: i32,
    bird: f32,
    n: f32,
}
/// I, vi, IV, V, iii, IV, ii, V: each one pure in itself.
const HILLS: [[f32; 4]; 8] = [
    [1.0, 3.0 / 2.0, 5.0 / 2.0, 9.0 / 4.0],
    [5.0 / 6.0, 5.0 / 4.0, 2.0, 3.0 / 1.0],
    [2.0 / 3.0, 1.0, 5.0 / 3.0, 5.0 / 2.0],
    [3.0 / 4.0, 3.0 / 2.0, 9.0 / 4.0, 15.0 / 8.0],
    [5.0 / 8.0, 5.0 / 4.0, 15.0 / 8.0, 3.0 / 1.0],
    [2.0 / 3.0, 4.0 / 3.0, 5.0 / 3.0, 5.0 / 2.0],
    [10.0 / 18.0, 10.0 / 9.0, 5.0 / 3.0, 8.0 / 3.0],
    [3.0 / 4.0, 9.0 / 8.0, 3.0 / 2.0, 2.0],
];
impl Meadow {
    fn new(g: f32) -> Meadow {
        Meadow { g, t: 0.0, clock: Clock::default(), pads: Held::new(Tone::Warm, 4, 100, 1.6, 2600.0, 0.6), folk: Held::new(Tone::Oo, 4, 150, 1.8, 3500.0, 1.0), root: g, chord: 7, last: 5, bird: 3.0, n: 0.0 }
    }
}
impl Score for Meadow {
    fn hall(&self) -> Hall {
        Hall { size: 1.25, long: 3.6, low: 0.9, dull: 6500.0, climb: 0.08, loud: 0.8 }
    }
    fn far(&self) -> f32 {
        18.0
    }
    fn tune(&self, step: i32) -> f32 {
        self.g * 2.0 * five(&GLAD, step)
    }
    fn pulse(&self) -> f32 {
        72.0
    }
    fn note(&mut self, s: &mut Stage, step: i32, loud: f32, at: Vec3, voice: Voice) {
        if voice == Voice::Low {
            // one of them has opened its eye, and says so
            let at = Where::At(at);
            for (k, r) in [0, 2, 3, 5, 7].into_iter().enumerate() {
                s.put(Kind::Vibes, self.tune(step % 5 + r), 0.30 * loud, at, 1.2, 0.35 + 0.14 * k as f32);
            }
            s.put(Kind::Felt, self.tune(step % 5) * 0.5, 0.28 * loud, at, 1.3, 0.35);
            return;
        }
        let hz = self.tune(step);
        let at = Where::At(at);
        match voice {
            Voice::Guide => {
                s.put(Kind::Vibes, hz, loud * 0.24, at, 1.4, 0.0);
                s.put(Kind::Kalimba, hz * 2.0, loud * 0.10, at, 1.4, 0.0);
            }
            _ => s.hit(Kind::Bell, hz * 2.0, loud * 0.4, at),
        }
    }
    /// A blossom, not a fanfare.
    fn open(&mut self, s: &mut Stage, much: f32) {
        let c = HILLS[self.chord];
        let first = s.dice.pick(&[0usize, 1, 2]);
        for k in 0..4 {
            let hz = c[(first + k) % 4] * self.g * if first + k > 3 { 8.0 } else { 4.0 };
            let late = 0.17 * k as f32 + s.dice.between(0.0, 0.04);
            s.put(if k % 2 == 0 { Kind::Kalimba } else { Kind::Vibes }, hz, 0.07 + 0.05 * much, Stage::sky(k as i64 * 7 + self.t as i64, 0.6, 4.0), 1.4, late);
        }
    }
    /// Out of the dark into the light: everything takes a breath.
    fn enter(&mut self, s: &mut Stage) {
        for (k, r) in [1.0, 1.5, 2.25, 2.5, 3.0, 4.0, 5.0].into_iter().enumerate() {
            s.put(Kind::Vibes, self.g * 2.0 * r, 0.085, Stage::sky(k as i64 * 5 + 2, 0.5, 4.0), 1.6, 0.10 * k as f32);
        }
        self.bird = 1.2;
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        self.t += STEP;
        self.clock.go(STEP * 72.0 / 60.0);
        self.n += (t[0] - self.n) * pace_block(2.0);
        let n = self.n;
        if let Some(k) = self.clock.on(1.0 / 8.0) {
            self.chord = k.rem_euclid(8) as usize;
            let c = HILLS[self.chord];
            self.root = c[0];
            self.pads.chord(c.iter().map(|r| r * self.g * 2.0));
            self.folk.chord([c[1], c[2], c[3], c[1] * 2.0].iter().map(|r| r * self.g * 2.0));
        }
        let c = HILLS[self.chord];
        if let Some(k) = self.clock.on(1.0) {
            s.env[2] = 0.9;
            s.env[0] = if k % 4 == 0 { 1.0 } else { s.env[0] };
            if k % 4 == 0 || k % 8 == 6 {
                s.put(Kind::Felt, c[0] * self.g, 0.20 + 0.05 * n.min(2.0), head(0.0, -0.2, 1.2), 0.5, 0.0);
            }
            // a second voice, when somebody is there to hear it
            if n > 1.4 && k % 2 == 1 {
                let r = c[1 + (k / 2).rem_euclid(3) as usize];
                s.put(Kind::Vibes, r * self.g * 4.0, 0.09 * ease(1.4, 2.4, n), Stage::sky(k * 5 + 3, 0.4, 7.0), 1.1, 0.0);
            }
        }
        // ---- tongues of metal, three to a beat, never quite the same and always on their way
        if let Some(k) = self.clock.on(3.0) {
            let m = k.rem_euclid(12);
            let strong = [1.0, 0.0, 0.45, 0.65, 0.0, 0.55, 0.85, 0.35, 0.0, 0.7, 0.0, 0.5][m as usize];
            if s.dice.roll() < strong * (0.55 + 0.12 * n.min(4.0)) {
                // (mostly to the neighbour, now and then the motif)
                let phrase = k.div_euclid(60).rem_euclid(3) == 1;
                self.last = if phrase { MOTIF[(k.rem_euclid(60) / 3).rem_euclid(5) as usize] + 5 } else { (self.last + s.dice.pick(&[-2, -1, -1, 0, 1, 1, 2, 3])).clamp(2, 13) };
                let near_ = |hz: f32| {
                    // the tone of the chord that is closest, more often than not
                    let mut best = (f32::MAX, hz);
                    for r in c {
                        for o in [2.0, 4.0, 8.0] {
                            let h = r * self.g * o;
                            let d = (h / hz).ln().abs();
                            if d < best.0 {
                                best = (d, h);
                            }
                        }
                    }
                    best.1
                };
                let hz = self.tune(self.last) * 2.0;
                let hz = if m % 3 == 0 && !phrase { near_(hz) } else { hz };
                let l = s.dice.between(0.15, 0.25) * (0.7 + 0.3 * strong);
                let late = s.dice.between(0.0, 0.012);
                s.put(Kind::Kalimba, hz, l, Stage::sky(self.last as i64 + 70, 0.5, 4.0), 0.9, late);
                s.env[4 + (k % 12) as usize] = 0.8;
            }
            // seeds
            if n > 2.4 && m % 2 == 1 && s.dice.roll() < 0.5 {
                let hz = s.dice.between(2600.0, 4200.0);
                let l = 0.012 * ease(2.4, 3.6, n);
                s.put(Kind::Tick, hz, l, Stage::sky(k * 7, 0.3, 5.0), 1.0, 0.0);
            }
        }
        // ---- somebody small, far away
        self.bird -= STEP;
        if self.bird < 0.0 {
            self.bird = s.dice.between(2.5, 8.0);
            let (hz, at) = (self.tune(s.dice.pick(&[12, 14, 15, 17])) * 2.0, Stage::sky((self.t * 10.0) as i64, 0.8, 26.0));
            let long = s.dice.between(0.05, 0.11);
            for i in 0..s.dice.between(2.0, 5.0) as i32 {
                let up = if i % 2 == 0 { 1.18 } else { 0.86 };
                s.blip(Blip::chirp(hz * (1.0 + 0.06 * i as f32), hz * up, long, 0.045, at));
            }
        }
        self.pads.loud = 0.17 + 0.03 * n.min(4.0);
        self.pads.open(1500.0 + 500.0 * n.min(5.0));
        self.pads.play(w, s);
        self.folk.loud = 0.05 * n.min(5.0) * ease(1.5, 4.0, n);
        self.folk.play(w, s);
    }
}

// ----------------------------------------------------------------------------------------------------------------------- the reef
/// told: 0 how deep, 1 the hidden direction, 2 how much of the sleeper one sees, 3 it is awake, 4 night, 5 near the hall, 6 the way out
pub struct Reef {
    e: f32,
    t: f32,
    clock: Clock,
    low: [Pad; 3],
    /// chords that lie next to each other along the hidden direction
    four: Vec<Pad>,
    metal: [Pad; 2],
    folk: Held,
    /// the breath of the one who sleeps
    breath: Pink,
    cave: Svf,
    bubble: f32,
    song: f32,
    /// one has just dived in
    plunge: f32,
}
const TIDES: [[f32; 4]; 4] = [[1.0, 3.0 / 2.0, 9.0 / 5.0, 12.0 / 5.0], [4.0 / 3.0, 8.0 / 5.0, 2.0, 12.0 / 5.0], [6.0 / 5.0, 3.0 / 2.0, 9.0 / 5.0, 9.0 / 4.0], [9.0 / 10.0, 27.0 / 20.0, 9.0 / 5.0, 9.0 / 4.0]];
impl Reef {
    fn new(e: f32) -> Reef {
        let p = |t, r: f32, s, pan, wet| {
            let mut p = Pad::new(t, e * r, s).at(pan, wet);
            p.glide = 0.12;
            p
        };
        Reef {
            e,
            t: 0.0,
            clock: Clock::default(),
            low: [p(Tone::Hollow, 0.5, 201, 0.0, 0.3), p(Tone::Warm, 1.0, 202, -0.3, 0.6), p(Tone::Warm, 1.5, 203, 0.3, 0.6)],
            four: (0..4).map(|i| p(Tone::Hollow, TIDES[0][i] * 2.0, 210 + i as u32, [-0.6, 0.5, -0.2, 0.7][i], 1.0)).collect(),
            metal: [p(Tone::Metal, 2.0, 220, -0.5, 1.2), p(Tone::Metal, 3.0, 221, 0.5, 1.2)],
            folk: Held::new(Tone::Ah, 5, 230, 1.4, 1800.0, 1.4),
            breath: Pink::new(77),
            cave: Svf::default(),
            bubble: 1.0,
            song: 0.0,
            plunge: 0.0,
        }
    }
}
impl Score for Reef {
    fn hall(&self) -> Hall {
        Hall { size: 1.35, long: 7.5, low: 1.35, dull: 2300.0, climb: 0.05, loud: 1.0 }
    }
    fn far(&self) -> f32 {
        26.0
    }
    fn tune(&self, step: i32) -> f32 {
        self.e * 2.0 * five(&DEEP, step)
    }
    fn pulse(&self) -> f32 {
        48.0
    }
    fn air(&self) -> (f32, f32) {
        (1.5, 0.12)
    }
    fn note(&mut self, s: &mut Stage, step: i32, loud: f32, at: Vec3, voice: Voice) {
        let hz = self.tune(step);
        if voice == Voice::Low {
            s.whale(hz * 0.5, 3.7, loud * 0.72, Where::At(at));
            // and everything around it answers
            let c = [0.5, 1.0, 3.0 / 2.0, 2.0, if matches!(step.rem_euclid(5), 1 | 4) { 5.0 / 2.0 } else { 12.0 / 5.0 }];
            self.folk.chord(c.into_iter().map(|r| r * hz));
            self.song = 1.0;
            return;
        }
        let at = Where::At(at);
        match voice {
            Voice::Guide => {
                s.put(Kind::Vibes, hz, loud * 0.24, at, 1.8, 0.0);
                s.put(Kind::Glass, hz * 2.0, loud * 0.045, at, 2.0, 0.0);
            }
            _ => s.put(Kind::Bell, hz, loud * 0.4, at, 1.6, 0.0),
        }
    }
    fn open(&mut self, s: &mut Stage, much: f32) {
        s.put(Kind::Gong, self.e, 0.42 * much, head(0.0, -0.2, 1.0), 1.6, 0.0);
        for (k, r) in [1.0, 1.5, 2.0].into_iter().enumerate() {
            s.put(Kind::Vibes, self.e * 2.0 * r, 0.10 * much, Stage::sky(k as i64 * 9 + 4, 0.3, 6.0), 2.0, 0.35 + 0.42 * k as f32);
        }
    }
    /// Under water, from one moment to the next.
    fn enter(&mut self, s: &mut Stage) {
        s.blip(Blip::sigh(self.e, 0.55));
        s.put(Kind::Gong, self.e, 0.20, head(0.0, -0.3, 1.0), 1.6, 0.0);
        self.plunge = 1.0;
        self.bubble = 0.0;
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        self.t += STEP;
        self.clock.go(STEP * 48.0 / 60.0);
        let (axis, seen, awake, dark, hall) = (t[1], t[2], t[3], t[4], t[5]);
        let on = ease(0.0, 3.0, self.t);
        // ---- swell and ebb
        let sea = 0.6 + 0.4 * sin1(self.t * 0.09);
        for (i, l) in [0.17, 0.20 * sea, 0.17 * (1.3 - sea)].into_iter().enumerate() {
            self.low[i].loud = l * on * (1.0 - 0.35 * dark);
            self.low[i].open = 700.0;
            self.low[i].play(w, &mut s.dry, &mut s.wet);
        }
        // ---- the wheel does not choose between chords, it goes through them: all that lies between them is there, too
        // (and the sea turns it a little by itself)
        let x = (axis * 1.6 + self.t * 0.058).rem_euclid(4.0);
        let (a, b, m) = (x as usize % 4, (x as usize + 1) % 4, ease(0.15, 0.85, x.fract()));
        let slow = self.clock.beat as f32 * 0.25;
        for i in 0..4 {
            let hz = |c: usize| (TIDES[c][i] * self.e * 2.0).ln();
            self.four[i].hz = mix(hz(a), hz(b), m).exp();
            self.four[i].loud = on * 0.13 * (0.55 + 0.45 * sin1(slow * 0.31 + i as f32 * 0.25)) * (1.0 - 0.6 * self.song);
            self.four[i].open = 2000.0 + 900.0 * (1.0 - (2.0 * m - 1.0).abs());
            self.four[i].play(w, &mut s.dry, &mut s.wet);
        }
        // (between two of them it is neither, and that sounds like metal)
        let odd = 1.0 - (2.0 * m - 1.0).abs();
        for (i, p) in self.metal.iter_mut().enumerate() {
            p.hz = self.four[i].hz * 0.5;
            p.loud = on * 0.10 * odd;
            p.open = 1800.0;
            p.play(w, &mut s.dry, &mut s.wet);
        }
        // ---- bells of coral
        if let Some(k) = self.clock.on(2.0) {
            let m = k.rem_euclid(16);
            let step = [0, -1, 5, -1, 3, -1, -1, 7, -1, 4, -1, -1, 2, -1, 6, -1][m as usize];
            s.env[(k.rem_euclid(5)) as usize] = 0.7;
            if step >= 0 && s.dice.roll() < 0.8 - 0.5 * self.song {
                let (l, late) = (s.dice.between(0.13, 0.21) * (1.0 - 0.45 * dark), s.dice.between(0.0, 0.05));
                s.put(Kind::Vibes, self.tune(step + (k.div_euclid(16) % 2 * 2) as i32), l, Stage::sky(k, 0.6, 9.0), 1.8, late);
                s.env[5 + (k.rem_euclid(8)) as usize] = 0.8;
            }
            if m % 4 == 2 && s.dice.roll() < 0.6 {
                s.put(Kind::Marimba, self.tune(step.max(0) + 5), 0.07, Stage::sky(k * 3 + 1, 0.5, 10.0), 2.0, 0.0);
            }
            // ---- at night there are stars
            if dark > 0.2 && s.dice.roll() < 0.55 * dark {
                let (step, late) = (s.dice.pick(&[10, 12, 13, 15, 17]), s.dice.between(0.0, 0.5));
                s.put(Kind::Glass, self.tune(step) * 2.0, 0.035 * dark, Stage::sky(k * 11, 1.2, 9.0), 2.2, late);
            }
        }
        self.bubble -= STEP;
        if self.bubble < 0.0 {
            // (a whole cloud of them comes along with whoever dives in)
            let p = self.plunge;
            self.bubble = mix(s.dice.between(0.25, 3.0), s.dice.between(0.015, 0.09), ease(0.05, 0.5, p));
            let at = if p > 0.1 { head(s.dice.between(-1.0, 1.0), s.dice.between(-0.6, 1.0), 0.6) } else { Stage::sky((self.t * 7.0) as i64, 0.4, 8.0) };
            for _ in 0..if p > 0.1 { 1 } else { s.dice.between(1.0, 4.0) as i32 } {
                let (hz, l) = (s.dice.between(260.0, 900.0) * mix(1.0, 0.7, p), s.dice.between(0.02, 0.07) * mix(1.0, 1.5, p));
                s.blip(Blip::drop(hz, l, at));
            }
        }
        self.plunge *= 1.0 - STEP * 1.1;
        // ---- somebody sleeps here
        let tide = ease(-0.2, 0.9, sin1(self.t * 0.115));
        let c = Cut::new(90.0 + 260.0 * tide, 0.9);
        let l = (0.06 * hall + 0.16 * seen) * (1.0 - awake) * (0.12 + 0.88 * tide);
        for i in 0..BLOCK {
            let v = self.cave.low(&c, self.breath.next()) * l;
            for e in 0..2 {
                s.dry[i][e] += v * 0.7;
                s.wet[i][e] += v * 0.6;
            }
        }
        self.song *= 1.0 - STEP * 0.33;
        self.folk.loud = 0.31 * ease(0.0, 0.7, self.song);
        self.folk.open(900.0 + 1700.0 * self.song);
        self.folk.play(w, s);
        if self.song > 0.5 {
            s.env[9] = self.song;
        }
    }
}

// ----------------------------------------------------------------------------------------------------------------------- the city
/// Five players, one bar of twelve steps. As far as the five directions are out of step, so far are they.
/// told: 0..4 how far each of them is off, 5 how much they are one, 6 for good, 7 how near the heart is, 8 the window
pub struct City {
    a: f32,
    t: f32,
    clock: Clock,
    at: [f64; 5],
    pads: Held,
    folk: Held,
    hum: [Pad; 2],
    chord: usize,
    glad: f32,
}
const N: i32 = -99;
const BARS: [[i32; 12]; 5] = [
    [0, N, N, 0, N, N, 0, N, 3, N, N, N],
    [5, N, 3, N, 5, N, N, 4, N, 5, N, N],
    [N, 7, N, 5, N, 7, N, N, 6, N, 7, N],
    [9, N, N, 8, N, N, 10, N, N, 8, N, N],
    [N, N, 12, N, N, 10, N, N, 12, N, 13, N],
];
/// before, and after: A minor, F, C, E minor; A, F sharp minor, D, E
const STREETS: [[f32; 4]; 4] = [[1.0, 3.0 / 2.0, 9.0 / 4.0, 12.0 / 5.0], [4.0 / 5.0, 6.0 / 5.0, 2.0, 12.0 / 5.0], [3.0 / 5.0, 6.0 / 5.0, 9.0 / 5.0, 3.0], [3.0 / 4.0, 3.0 / 2.0, 9.0 / 5.0, 9.0 / 4.0]];
const LIGHTS: [[f32; 4]; 4] = [[1.0, 3.0 / 2.0, 5.0 / 2.0, 9.0 / 4.0], [5.0 / 6.0, 5.0 / 4.0, 2.0, 3.0], [2.0 / 3.0, 4.0 / 3.0, 5.0 / 3.0, 5.0 / 2.0], [3.0 / 4.0, 3.0 / 2.0, 9.0 / 4.0, 15.0 / 8.0]];
impl City {
    fn new(a: f32) -> City {
        City { a, t: 0.0, clock: Clock::default(), at: [0.0; 5], pads: Held::new(Tone::Warm, 4, 300, 1.1, 1800.0, 0.6), folk: Held::new(Tone::Ah, 4, 340, 1.4, 4200.0, 1.0), hum: [Pad::new(Tone::Bright, a * 0.5, 350).at(-0.4, 0.3), Pad::new(Tone::Bright, a * 0.5005, 351).at(0.4, 0.3)], chord: 3, glad: 0.0 }
    }
    fn way(j: usize, y: f32, far: f32) -> Where {
        let a = 0.2 * j as f32;
        Where::Sky(Vec3::new(sin1(a + 0.25), y, sin1(a)) * far)
    }
}
impl Score for City {
    fn hall(&self) -> Hall {
        Hall { size: 0.95, long: 3.4, low: 0.95, dull: 5200.0, climb: 0.05, loud: 0.8 }
    }
    fn far(&self) -> f32 {
        30.0
    }
    fn tune(&self, step: i32) -> f32 {
        self.a * 2.0 * if self.glad > 0.5 { five(&GLAD, step) } else { five(&DEEP, step) }
    }
    fn pulse(&self) -> f32 {
        108.0
    }
    /// All five of them, once around.
    fn enter(&mut self, s: &mut Stage) {
        for j in 0..5 {
            s.put(Kind::Box, self.tune([0, 3, 5, 7, 9][j]) * 2.0, 0.085, City::way(j * 2 % 5, 0.4, 5.0), 1.4, 0.11 * j as f32);
        }
        s.put(Kind::Gong, self.a, 0.14, head(0.0, 0.0, 1.0), 1.3, 0.0);
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        self.t += STEP;
        self.glad = t[6];
        self.clock.go(STEP * 108.0 / 60.0);
        let (one, heart) = (t[5], t[7]);
        let on = ease(0.0, 4.0, self.t);
        let lights = self.glad > 0.5;
        if let Some(k) = self.clock.on(1.0 / 6.0) {
            self.chord = k.rem_euclid(4) as usize;
            let c = if lights { LIGHTS } else { STREETS }[self.chord];
            self.pads.chord(c.iter().map(|r| r * self.a * 2.0));
            self.folk.chord(c.iter().map(|r| r * self.a * 2.0 * if *r < 1.3 { 2.0 } else { 1.0 }));
        }
        let c = if lights { LIGHTS } else { STREETS }[self.chord];
        // ---- the five. Nearer to the heart one hears more of them
        for j in 0..5 {
            let to = self.clock.beat * 4.0 + (t[j] * 9.0) as f64;
            let was = self.at[j];
            // (a hand that spins the wheel must not set off an avalanche)
            self.at[j] += (to - was).clamp(-0.02, 0.02);
            let (x, y) = (was.floor(), self.at[j].floor());
            if x == y {
                continue;
            }
            let k = if y > x { y } else { x } as i64;
            let step = BARS[j][k.rem_euclid(12) as usize];
            let here = ease(0.0, 0.25, heart * 1.2 + 0.32 - j as f32 * 0.2);
            if step == N || here < 0.02 {
                continue;
            }
            // (as long as they do not agree they also listen: each of them, except the first, is silent now and then)
            if j > 0 && one < 0.5 && (k.div_euclid(12) + 3 * j as i64).rem_euclid(8) < 3 {
                continue;
            }
            // (nobody plays every bar the same: it swells and ebbs over four of them, for each of the five at another time)
            let tide = 0.80 + 0.20 * sin1(k as f32 / 48.0 + 0.2 * j as f32);
            let hard = [1.0, 0.62, 0.72, 0.82, 0.60, 0.74, 0.92, 0.62, 0.78, 0.84, 0.66, 0.74][k.rem_euclid(12) as usize] * s.dice.between(0.82, 1.0) * tide;
            // (when they are together they need not shout any more)
            let l = [0.27, 0.21, 0.18, 0.17, 0.125][j] * here * hard * on * (1.0 - 0.28 * one);
            let hz = self.tune(step);
            let at = City::way(j, 0.25, 9.0);
            match j {
                0 => s.put(Kind::Marimba, hz, l, at, 0.85, 0.0),
                1 | 2 => s.put(Kind::Marimba, hz, l, at, 1.0, 0.0),
                3 => s.put(Kind::Vibes, hz, l * 0.7, at, 0.9, 0.0),
                _ => s.put(Kind::Box, hz, l * 0.7, at, 1.0, 0.0),
            }
            s.env[j] = 1.0;
            s.env[5 + (k.rem_euclid(11)) as usize] = 0.9;
        }
        // ---- and when they are one, the whole city is
        let beat = self.clock.on(2.0);
        if let Some(k) = beat {
            let root = c[0] * self.a * if c[0] > 0.9 { 0.5 } else { 1.0 };
            if one > 0.35 && k % 2 == 0 {
                s.blip(Blip::kick(self.a * 0.45, 0.48 * ease(0.35, 0.9, one)));
                s.env[4] = 1.0;
            }
            let l = mix(0.10, 0.26, ease(0.3, 0.9, one)) * on * ease(0.1, 0.6, heart + one);
            if one > 0.35 && k % 2 == 1 || one <= 0.35 && k % 12 == 0 {
                s.put(Kind::Felt, root, l, head(0.0, -0.2, 1.0), 0.25, 0.0);
            }
            if one > 0.5 && k % 2 == 1 {
                let l = 0.022 * ease(0.5, 1.0, one);
                s.put(Kind::Tick, 5200.0, l, head(0.5, 0.1, 1.0), 0.6, 0.0);
            }
        }
        // (everything draws a breath after each blow)
        let duck = 1.0 - 0.28 * one * s.env[4];
        for p in &mut self.hum {
            p.loud = 0.055 * on * duck;
            p.open = 170.0 + 380.0 * one;
            p.play(w, &mut s.dry, &mut s.wet);
        }
        self.pads.loud = on * (0.17 + 0.13 * one) * duck;
        self.pads.open(1100.0 + 2600.0 * one);
        self.pads.play(w, s);
        self.folk.loud = 0.26 * ease(0.5, 1.0, one) * self.glad * duck;
        self.folk.play(w, s);
    }
}

// ---------------------------------------------------------------------------------------------------------------------- the rooms
/// A waltz, and every room plays it after the one before. Where space is bent, so are the intervals.
/// told: 0 how many rooms meet, 1 how closed it is, 2 the ball, 3 one's own voice
pub struct Rooms {
    f: f32,
    t: f32,
    clock: Clock,
    glass: Held,
    ball: Held,
    chord: usize,
    bend: f32,
    line: usize,
    /// what the other rooms still have to say
    past: Vec<[f32; 2]>,
    i: usize,
    dull: [[Soft; 2]; 12],
}
/// F sharp minor, D, B minor, E, A, D, B minor, C sharp
const WALTZ: [[f32; 4]; 8] = [
    [1.0, 6.0 / 5.0, 3.0 / 2.0, 9.0 / 4.0],
    [4.0 / 5.0, 1.0, 6.0 / 5.0, 3.0 / 2.0],
    [2.0 / 3.0, 4.0 / 5.0, 1.0, 6.0 / 5.0],
    [9.0 / 10.0, 9.0 / 8.0, 27.0 / 20.0, 9.0 / 5.0],
    [3.0 / 5.0, 3.0 / 4.0, 9.0 / 10.0, 9.0 / 8.0],
    [4.0 / 5.0, 1.0, 6.0 / 5.0, 9.0 / 5.0],
    [2.0 / 3.0, 4.0 / 5.0, 1.0, 3.0 / 2.0],
    [3.0 / 4.0, 15.0 / 16.0, 9.0 / 8.0, 27.0 / 20.0],
];
/// (in halves of a quarter; a note, then nothing)
const SONG: [[i32; 6]; 8] = [[7, N, N, N, 8, N], [7, N, N, 5, N, N], [6, N, N, N, 5, N], [4, N, N, N, N, N], [5, N, N, N, 7, N], [10, N, N, 9, N, N], [8, N, N, N, 7, N], [6, N, N, N, N, N]];
const APART: usize = 10_560;
impl Rooms {
    fn new(f: f32) -> Rooms {
        Rooms { f, t: 0.0, clock: Clock::default(), glass: Held::new(Tone::Glass, 4, 400, 0.9, 5000.0, 0.8), ball: Held::new(Tone::Ah, 5, 430, 2.0, 3000.0, 1.0), chord: 7, bend: 1.0, line: 0, past: vec![[0.0; 2]; 1 << 17], i: 0, dull: Default::default() }
    }
    /// A pure interval, seen in a space that is not flat.
    fn bent(&self, r: f32) -> f32 {
        self.f * 2.0 * r.powf(self.bend)
    }
}
impl Score for Rooms {
    fn hall(&self) -> Hall {
        Hall { size: 0.55, long: 2.2, low: 0.9, dull: 4300.0, climb: 0.0, loud: 0.7 }
    }
    fn far(&self) -> f32 {
        5.0
    }
    fn tune(&self, step: i32) -> f32 {
        self.bent(five(&DEEP, step))
    }
    fn pulse(&self) -> f32 {
        60.0 / 0.88
    }
    fn air(&self) -> (f32, f32) {
        (0.5, 0.6)
    }
    /// (and what opens here, too)
    fn open(&mut self, s: &mut Stage, much: f32) {
        for (i, r) in WALTZ[self.chord].into_iter().enumerate() {
            s.put(Kind::Felt, self.bent(r) * if i == 0 { 0.5 } else { 1.0 }, (0.10 + 0.05 * much) * (1.0 - 0.12 * i as f32), head(0.25 * i as f32 - 0.35, 0.0, 1.0), 0.9, 0.09 * i as f32);
        }
    }
    /// One chord, and then every room says it.
    fn enter(&mut self, s: &mut Stage) {
        for (i, r) in WALTZ[0].into_iter().enumerate() {
            s.put(Kind::Felt, self.bent(r), 0.17 - 0.02 * i as f32, head(0.2 * i as f32 - 0.3, 0.0, 1.0), 0.8, 0.02 * i as f32);
        }
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        self.t += STEP;
        // a room is .22 s away: four rooms to a quarter
        self.clock.go(STEP / 0.88);
        let was = self.bend;
        self.bend = 1.0 + 0.026 * (t[0] - 4.0);
        let on = ease(0.0, 2.5, self.t);
        let closed = t[1];
        if let Some(k) = self.clock.on(1.0 / 3.0) {
            self.chord = k.rem_euclid(8) as usize;
            let c = WALTZ[self.chord];
            self.glass.chord(c.iter().map(|r| self.f * 4.0 * r.powf(self.bend)));
            self.ball.chord([0.5, 1.0, 1.5, 2.0, 2.5].iter().map(|r| self.f * 2.0 * WALTZ[self.chord][0] * *r));
        }
        let c = WALTZ[self.chord];
        // (what is held feels every turn of the wheel)
        self.glass.bend((1.35f32).powf(self.bend - was));
        if let Some(k) = self.clock.on(1.0) {
            let m = k.rem_euclid(3);
            let l = on * (1.0 - 0.45 * t[2]);
            if m == 0 {
                s.put(Kind::Felt, self.bent(c[0]) * 0.5, 0.34 * l, head(-0.3, -0.2, 1.0), 0.5, 0.0);
                s.env[0] = 1.0;
            } else {
                for (i, r) in c[1..].iter().enumerate() {
                    s.put(Kind::Felt, self.bent(*r), (0.135 - 0.015 * i as f32) * l, head(0.15 * i as f32, 0.0, 1.0), 0.6, 0.004 * i as f32);
                }
                s.env[m as usize] = 0.7;
            }
        }
        if let Some(k) = self.clock.on(2.0) {
            let bar = k.div_euclid(6);
            self.line = bar.rem_euclid(8) as usize;
            // (every other time only the rooms remember it)
            let step = SONG[self.line][k.rem_euclid(6) as usize];
            if step != N && bar.div_euclid(8) % 3 != 2 {
                let late = s.dice.between(0.004, 0.018);
                s.put(Kind::Felt, self.tune(step), 0.29 * on, head(0.25, 0.1, 0.9), 0.8, late);
                s.put(Kind::Box, self.tune(step) * 2.0, 0.036 * on, head(-0.25, 0.3, 0.9), 1.0, 0.01);
                s.env[4 + step.rem_euclid(10) as usize] = 1.0;
            }
        }
        self.glass.loud = on * 0.062;
        self.glass.play(w, s);
        self.ball.loud = 0.34 * ease(0.2, 1.0, t[2]);
        self.ball.play(w, s);
        // ---- room after room after room
        for i in 0..BLOCK {
            let mut o = [0.0f32; 2];
            for n in 0..12 {
                let at = (self.i + (1 << 17) - (n + 1) * APART) & ((1 << 17) - 1);
                // in open space there is more and more of it, and each is fainter; where it is closed, everything comes back at once
                let back = closed * (-((n as f32 - 7.0) / 1.1).powi(2)).exp();
                let g = 0.34 * (0.74 - 0.10 * (t[0] - 4.0).max(0.0) * 0.5 + 0.08 * closed).powi(n as i32) + 0.42 * back;
                let k = 0.42 / (1.0 + 0.45 * n as f32);
                let side = if n % 2 == 0 { [1.0, 0.35] } else { [0.35, 1.0] };
                for e in 0..2 {
                    o[e] += self.dull[n][e].low(k, self.past[at][e]) * g * side[e];
                }
            }
            self.past[self.i & ((1 << 17) - 1)] = s.dry[i];
            self.i += 1;
            for e in 0..2 {
                s.dry[i][e] += o[e] * 0.55;
                s.wet[i][e] += o[e] * 0.35;
            }
        }
    }
}

// ----------------------------------------------------------------------------------------------------------------------- the nest
/// Tones that rise for ever and are never higher, a rhythm that hurries for ever and is never faster. And in it one melody that is like
/// the place: every other note of it is the same melody again, half as fast and an octave lower. Seven play it at once.
/// told: 0 how deep one is, 1 how much is in line, 2..4 each of the three, 5 the way out
pub struct Nest {
    b: f32,
    t: f32,
    /// octaves, and times twice as fast: it is the same number
    up: f64,
    rings: Vec<Pad>,
    /// how far each of the seven has counted, and who it is
    steps: [(f64, i64); 7],
    choir: Held,
    octave: i64,
    was: f32,
}
/// Fifteen notes. Number 2n is always the same as number n: so many of them have to be alike, and one hears it
/// (0 | 1 2 4 8 | 3 6 12 9 | 5 10 | 7 14 13 11).
const ALIKE: [i32; 15] = [0, 3, 3, 5, 3, 4, 5, 8, 3, 5, 4, 8, 5, 8, 8];
impl Nest {
    fn new(b: f32) -> Nest {
        Nest { b, t: 0.0, up: 0.0, rings: (0..14).map(|i| Pad::new(if i < 7 { Tone::Hollow } else { Tone::Warm }, 200.0, 500 + i).at(if i % 2 == 0 { -0.55 } else { 0.55 }, 0.8)).collect(), steps: std::array::from_fn(|k| (0.0, k as i64)), choir: Held::new(Tone::Ah, 5, 540, 1.8, 2200.0, 1.1), octave: i64::MIN, was: f32::NAN }
    }
    /// How loud something is that is so many octaves above the lowest: in the middle it is there, at both ends it is not.
    fn hill(x: f32, w: f32) -> f32 {
        (0.5 - 0.5 * sin1(x / w + 0.25)).powf(1.4)
    }
}
const FOURTHS: [f32; 5] = [1.0, 9.0 / 8.0, 4.0 / 3.0, 3.0 / 2.0, 16.0 / 9.0];
impl Score for Nest {
    fn hall(&self) -> Hall {
        Hall { size: 1.0, long: 5.0, low: 1.1, dull: 5000.0, climb: 0.08, loud: 0.9 }
    }
    fn tune(&self, step: i32) -> f32 {
        // (everybody here rises along with everything)
        self.b * 2.0 * five(&FOURTHS, step) * (self.up.rem_euclid(1.0) as f32).exp2()
    }
    fn far(&self) -> f32 {
        9.0
    }
    fn pulse(&self) -> f32 {
        90.0
    }
    fn air(&self) -> (f32, f32) {
        (0.6, 1.2)
    }
    /// Further in, and further in, and further in.
    fn enter(&mut self, s: &mut Stage) {
        for k in 0..7 {
            s.put(Kind::Box, self.tune([0, 3, 5][k % 3] + 5 * (k / 3) as i32), 0.085 * (1.0 - 0.09 * k as f32), Stage::sky(k as i64 * 3, 0.8, 4.0), 1.5, 1.05 * (1.0 - 0.80f32.powi(k as i32)));
        }
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        self.t += STEP;
        let on = ease(0.0, 4.0, self.t);
        // (whoever flies in hears it rise; whoever stays hears it rise, too, only not so soon)
        let z = t[0];
        let dz = if self.was.is_nan() { 0.0 } else { (z - self.was).clamp(-0.02, 0.02) };
        self.was = z;
        let line = t[1];
        let was = self.up;
        self.up += (dz * 0.26 + STEP * 0.0115) as f64;
        // (when the first becomes the second, the counting goes on where it was)
        if self.up.floor() > was.floor() {
            self.steps.rotate_right(1);
            self.steps[0] = (self.steps[1].0 * 0.5, self.steps[1].1 - 1);
        } else if self.up.floor() < was.floor() {
            self.steps.rotate_left(1);
            self.steps[6] = (self.steps[5].0 * 2.0, self.steps[5].1 + 1);
        }
        let u = self.up.rem_euclid(1.0) as f32;
        // it breathes: for a while there is more of the tones, for a while more of the melody
        let tide = 0.5 + 0.5 * sin1(self.t * 0.031 + 0.6);
        // ---- two tones a fifth apart, each in seven octaves
        for i in 0..14 {
            let k = (i % 7) as f32 + (u + if i < 7 { 0.0 } else { 0.584_962_5 }).fract();
            let p = &mut self.rings[i];
            let hz = self.b * 0.25 * k.exp2();
            // (the lowest becomes the highest while nobody hears either)
            if (p.hz / hz).ln().abs() > 0.3 {
                p.jump(hz);
            }
            p.hz = hz;
            p.glide = 0.004;
            p.swell = 0.02;
            p.loud = on * mix(0.075, 0.140, tide) * (1.0 - 0.55 * line) * Nest::hill(k, 7.0);
            p.open = 1500.0 + 2200.0 * line;
            p.play(w, &mut s.dry, &mut s.wet);
        }
        // ---- the seven, each twice as fast as the last one and an octave higher: wherever two of them meet, it is on the same note
        for k in 0..7 {
            let x = k as f32 + u;
            let l = Nest::hill(x, 7.0);
            let (was, who) = self.steps[k];
            self.steps[k].0 += (0.100 * x.exp2() * STEP) as f64;
            if self.steps[k].0.floor() != was.floor() && l > 0.02 {
                let n = self.steps[k].0 as i64;
                let step = ALIKE[n.rem_euclid(15) as usize];
                let hz = self.b * 2.0 * five(&FOURTHS, step) * (x - 3.0).exp2();
                // (what is slow is large and soft, what is fast is small)
                let (kind, much) = match x + s.dice.between(-0.25, 0.25) {
                    x if x < 2.0 => (Kind::Felt, 0.26),
                    x if x < 3.5 => (Kind::Vibes, 0.20),
                    x if x < 4.8 => (Kind::Kalimba, 0.15),
                    _ => (Kind::Box, 0.055),
                };
                // (each of them comes and goes, in its own time, and so it is never the same crowd)
                let much = much * (0.35 + 0.65 * ease(-0.7, 0.5, sin1(self.t * 0.021 + who.rem_euclid(7) as f32 * 0.37)));
                let first = if n.rem_euclid(15) == 0 { 1.0 } else { 0.78 };
                s.put(kind, hz, much * l * on * first * mix(1.0, 0.72, tide), Stage::sky(n * 3 + who, 0.8, 5.0), 1.0, 0.0);
                s.env[k] = l;
                s.env[7 + n.rem_euclid(9) as usize] = 0.8 * l;
                if k == 3 {
                    s.env[2] = s.env[2].max(0.6);
                }
                // (far below, something like a heart)
                if (2.0..4.0).contains(&x) && who.rem_euclid(2) == 0 {
                    s.put(Kind::Skin, self.b * 1.5, 0.07 * l * on, head(0.0, -0.3, 1.0), 0.6, 0.0);
                }
            }
        }
        // ---- what is in line sings, and it rises, too
        self.choir.loud = 0.21 * line * (0.55 + 0.45 * t[5].min(1.0));
        self.choir.bend(((self.up - was) as f32).exp2());
        if self.octave != self.up.floor() as i64 {
            self.octave = self.up.floor() as i64;
            let b = self.b * u.exp2();
            self.choir.chord([1.0, 1.5, 2.0, 2.25, 3.0].into_iter().map(|r| r * b));
        }
        self.choir.play(w, s);
    }
}

// ------------------------------------------------------------------------------------------------------------------------ the day
/// Here the hour is a place, and so is the music: whoever walks back hears it backwards, and whoever stands still hears one moment.
/// told: 0 the hour in days, 1 how far space has turned into time, 2 how many leaps of the ball since the beginning, 3 the moon
pub struct Day {
    e: f32,
    t: f32,
    beat: f64,
    pads: Held,
    folk: Held,
    chord: i64,
    bird: f32,
    speed: f32,
}
const HOURS: [[f32; 4]; 4] = [[1.0, 3.0 / 2.0, 5.0 / 2.0, 9.0 / 4.0], [2.0 / 3.0, 4.0 / 3.0, 5.0 / 3.0, 5.0 / 2.0], [9.0 / 16.0, 9.0 / 8.0, 4.0 / 3.0, 5.0 / 3.0], [3.0 / 4.0, 3.0 / 2.0, 2.0, 5.0 / 2.0]];
/// What the piano plays: four to a chord, eight chords. (It begins with the motif, and nobody may hear it backwards without noticing how
/// much alike it is)
const EVENING: [i32; 32] = [5, 7, 9, 7, 12, N, N, 11, 10, N, 9, N, 8, N, 7, 6, 5, 7, 9, 7, 10, N, 9, 7, 6, N, 8, N, 7, N, N, N];
const DUSK: [[f32; 4]; 4] = [[5.0 / 6.0, 5.0 / 4.0, 2.0, 5.0 / 2.0], [2.0 / 3.0, 5.0 / 4.0, 5.0 / 3.0, 5.0 / 2.0], [5.0 / 9.0, 4.0 / 3.0, 5.0 / 3.0, 2.0], [3.0 / 4.0, 9.0 / 8.0, 15.0 / 8.0, 5.0 / 2.0]];
impl Day {
    fn new(e: f32) -> Day {
        Day { e, t: 0.0, beat: 0.0, pads: Held::new(Tone::Warm, 4, 600, 1.0, 3000.0, 0.7), folk: Held::new(Tone::Oo, 4, 640, 1.6, 3500.0, 1.0), chord: i64::MIN, bird: 1.0, speed: 0.0 }
    }
}
impl Score for Day {
    fn hall(&self) -> Hall {
        Hall { size: 1.3, long: 4.0, low: 0.9, dull: 6000.0, climb: 0.10, loud: 0.8 }
    }
    fn far(&self) -> f32 {
        24.0
    }
    fn tune(&self, step: i32) -> f32 {
        self.e * 2.0 * five(&GLAD, step)
    }
    fn pulse(&self) -> f32 {
        75.0
    }
    fn note(&mut self, s: &mut Stage, step: i32, loud: f32, at: Vec3, voice: Voice) {
        let (hz, w) = (self.tune(step), Where::At(at));
        if voice == Voice::Pluck {
            s.put(Kind::Harp, hz * 2.0, 0.24 * loud, w, 1.0, 0.0);
            s.put(Kind::Box, hz * 4.0, 0.08 * loud, w, 1.2, 0.0);
            s.put(Kind::Skin, self.e * 1.5, 0.10 * loud, w, 0.5, 0.0);
            s.env[(step.rem_euclid(10)) as usize] = 1.0;
        } else if voice == Voice::Guide {
            s.put(Kind::Vibes, hz, loud * 0.24, w, 1.4, 0.0);
            s.put(Kind::Glass, hz * 2.0, loud * 0.05, w, 1.6, 0.0);
        } else {
            s.hit(Kind::Bell, hz * 2.0, loud * 0.4, w);
        }
    }
    /// Out into the open.
    fn enter(&mut self, s: &mut Stage) {
        for (k, r) in [1.0, 1.5, 2.0, 2.5, 3.0, 4.5].into_iter().enumerate() {
            s.put(Kind::Harp, self.e * 2.0 * r, 0.12, Stage::sky(k as i64 * 3, 0.3, 4.0), 1.4, 0.075 * k as f32);
        }
        self.bird = 0.8;
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        self.t += STEP;
        let on = ease(0.0, 4.0, self.t);
        let hour = t[0];
        let night = ease(0.52, 0.72, hour);
        let to = t[2] as f64;
        if self.chord == i64::MIN {
            self.beat = to;
        }
        let was = self.beat;
        // (the numbers come once in a picture; the way between them is walked evenly)
        self.beat += (to - self.beat) * pace_block(0.05) as f64;
        self.speed += (((self.beat - was) as f32 / STEP).abs() - self.speed) * pace_block(0.4);
        let c = (self.beat * 0.5).floor() as i64;
        let set = if hour > 0.42 { DUSK } else { HOURS };
        if c != self.chord {
            self.chord = c;
            let c = set[c.rem_euclid(4) as usize];
            self.pads.chord(c.iter().map(|r| r * self.e * 2.0));
            self.folk.chord(c.iter().map(|r| r * self.e * if *r < 1.2 { 4.0 } else { 2.0 }));
        }
        let c = set[self.chord.rem_euclid(4) as usize];
        // ---- eight small steps for every leap of the ball, in whichever direction
        let (x, y) = ((was * 8.0).floor(), (self.beat * 8.0).floor());
        if x != y && self.t > 0.5 {
            let k = if y > x { y } else { x } as i64;
            let m = k.rem_euclid(16);
            if m == 0 || m == 10 {
                s.put(Kind::Felt, c[0] * self.e * if c[0] < 0.7 { 2.0 } else { 1.0 }, 0.20 * on, head(0.0, -0.2, 1.0), 0.4, 0.0);
                s.env[0] = 1.0;
            }
            // the left hand rocks, and leaves room
            if [true, false, true, true, false, true, false, true][m.rem_euclid(8) as usize] {
                let r = [c[1], c[2], c[3], c[2], c[1] * 2.0, c[3], c[2], c[1]][m.rem_euclid(8) as usize];
                let l = on * mix(0.080, 0.055, night) * if m % 4 == 0 { 1.0 } else { 0.75 };
                let late = s.dice.between(0.0, 0.012);
                s.put(if night > 0.5 { Kind::Vibes } else { Kind::Kalimba }, r * self.e * 2.0, l, Stage::sky(m * 3 + 11, 0.5, 6.0), 1.0, late);
                s.env[1 + (m % 8) as usize] = 0.8;
            }
            // and the right one sings, slowly
            if k.rem_euclid(4) == 0 {
                let i = k.div_euclid(4).rem_euclid(32) as usize;
                if EVENING[i] != N {
                    let hz = self.tune(EVENING[i]);
                    let l = on * mix(0.29, 0.23, night) * [1.0, 0.82, 0.92, 0.78][i % 4];
                    let late = s.dice.between(0.004, 0.026);
                    s.put(Kind::Felt, hz, l, head(0.28, 0.1, 0.9), 0.9, late);
                    s.put(Kind::Glass, hz * 2.0, l * 0.09 * night, Stage::sky(k, 0.9, 7.0), 1.8, late);
                    s.env[9 + i % 7] = 1.0;
                }
            }
        }
        // ---- by day small birds, at night crickets
        self.bird -= STEP * mix(1.0, 2.4, night);
        if self.bird < 0.0 {
            self.bird = s.dice.between(1.5, 6.0);
            let at = Stage::sky((self.t * 9.0) as i64, mix(0.9, 0.1, night), 34.0);
            if night < 0.5 {
                let hz = self.tune(s.dice.pick(&[13, 14, 15, 17])) * 2.0;
                for i in 0..s.dice.between(2.0, 4.0) as i32 {
                    s.blip(Blip::chirp(hz * (1.0 + 0.08 * i as f32), hz * if i % 2 == 0 { 0.84 } else { 1.2 }, 0.08, 0.05, at));
                }
            } else {
                for i in 0..6 {
                    s.put(Kind::Tick, 4300.0, 0.010, at, 0.8, i as f32 * 0.055);
                }
            }
        }
        // ---- a moment that is held: the slower time goes, the more of it one hears
        let still = 1.0 - ease(0.0, 0.35, self.speed);
        self.pads.loud = on * (0.19 + 0.10 * still * t[1]);
        self.pads.open(mix(3000.0, 1500.0, night) + 2500.0 * still * t[1]);
        self.pads.play(w, s);
        self.folk.loud = on * (0.05 + 0.10 * night + 0.16 * still * t[1] + 0.2 * t[3]);
        self.folk.play(w, s);
    }
}

// ---------------------------------------------------------------------------------------------------------------------- the choir
/// Twelve voices, one for each ring. First everybody sings alone; then they hear each other; then they are overtones of one tone
/// that nobody sings; and then they are that tone, and then it is quiet.
/// told: 0 how open the rooms are, 1 how far it has gone, 2 how long it has been over, 3 how far from the middle one is
pub struct Choir {
    a: f32,
    t: f32,
    voices: Vec<Pad>,
    bright: [Pad; 3],
    floor: [Pad; 2],
    clock: Clock,
    chord: usize,
    sway: [f32; 12],
    from: [f32; 12],
    peak: bool,
    last: Pad,
}
const SMALL: [[f32; 12]; 6] = [
    [1.0, 1.5, 2.0, 2.0, 2.25, 3.0, 2.5, 3.0, 4.0, 3.0, 4.5, 5.0],
    [0.833_333, 1.25, 1.666_667, 2.0, 2.0, 2.5, 2.5, 3.0, 3.333_333, 3.333_333, 4.0, 5.0],
    [0.666_667, 1.333_333, 1.666_667, 2.0, 2.0, 2.666_667, 2.5, 3.333_333, 4.0, 3.333_333, 4.0, 5.333_333],
    [0.75, 1.5, 1.5, 1.875, 2.25, 2.25, 3.0, 3.0, 3.75, 3.375, 4.5, 6.0],
    [1.0, 1.5, 1.875, 2.25, 2.5, 3.0, 3.0, 3.75, 4.5, 3.75, 5.0, 6.0],
    [0.666_667, 1.0, 1.666_667, 2.0, 2.5, 2.666_667, 3.0, 3.333_333, 4.0, 4.5, 5.0, 6.0],
];
/// overtones of a D that is an octave and a half below
const ALL: [f32; 12] = [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0, 14.0, 16.0];
impl Choir {
    fn new(a: f32) -> Choir {
        let v = |i: usize| {
            let mut p = Pad::new(if i % 3 == 1 { Tone::Oo } else { Tone::Ah }, a * SMALL[0][i], 700 + i as u32).at(sin1(i as f32 / 12.0 + 0.04) * 0.85, 1.0);
            p.glide = 0.20;
            p.swell = 0.5;
            p
        };
        let p = |t, r: f32, s, pan| Pad::new(t, a * r, s).at(pan, 0.8);
        Choir { a, t: 0.0, voices: (0..12).map(v).collect(), bright: [p(Tone::Bright, 4.0 / 3.0, 730, 0.0), p(Tone::Bright, 8.0 / 3.0, 731, -0.6), p(Tone::Bright, 4.0, 732, 0.6)], floor: [p(Tone::Hollow, 1.0 / 3.0, 740, 0.0), p(Tone::Warm, 2.0 / 3.0, 741, 0.0)], clock: Clock::default(), chord: 0, sway: std::array::from_fn(|i| i as f32 * 0.083), from: [0.0; 12], peak: false, last: p(Tone::Glass, 8.0 / 3.0, 750, 0.0) }
    }
}
impl Score for Choir {
    fn hall(&self) -> Hall {
        Hall { size: 1.4, long: 8.5, low: 1.1, dull: 5600.0, climb: 0.16, loud: 1.0 }
    }
    fn far(&self) -> f32 {
        16.0
    }
    fn tune(&self, step: i32) -> f32 {
        self.a * 2.0 * five(&GLAD, step)
    }
    fn pulse(&self) -> f32 {
        60.0
    }
    fn air(&self) -> (f32, f32) {
        (0.4, 1.0)
    }
    /// Nothing may fall into their song: far away, one bell.
    fn open(&mut self, s: &mut Stage, much: f32) {
        s.put(Kind::Bell, self.a * 2.0, 0.045 + 0.035 * much, Stage::sky((self.t * 3.0) as i64, 1.0, 14.0), 2.4, 0.0);
    }
    fn enter(&mut self, s: &mut Stage) {
        s.put(Kind::Gong, self.a * 2.0 / 3.0, 0.22, head(0.0, 0.0, 1.0), 1.8, 0.0);
        s.put(Kind::Glass, self.a * 4.0, 0.06, Stage::sky(5, 1.0, 8.0), 2.2, 0.5);
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        self.t += STEP;
        let (open, go) = (t[0], t[1]);
        // (it breathes sooner and sooner)
        self.clock.go(STEP * mix(0.14, 0.30, open));
        let d = self.a / 3.0;
        if let Some(k) = self.clock.on(1.0) {
            self.chord = k.rem_euclid(6) as usize;
        }
        let hands = ease(0.62, 0.95, open);
        let quiet = ease(0.86, 1.0, go);
        for i in 0..12 {
            self.sway[i] = (self.sway[i] + STEP * (0.061 + 0.0083 * ((i * 5) % 12) as f32)).fract();
            // one after the other they come out of their rooms
            let there = ease(0.0, 0.10, open + 0.10 - i as f32 * 0.043 + ease(0.0, 6.0, self.t) * 0.03);
            let alone = (0.5 + 0.5 * sin1(self.sway[i])).powf(mix(2.6, 0.5, open));
            let l = there * mix(alone, 1.0, hands);
            let small = SMALL[self.chord][i] * self.a;
            let all = ALL[i] * d * 2.0;
            // (each takes the next chord when it is ready)
            let want = if hands > 0.02 + 0.07 * i as f32 { all } else { small };
            let p = &mut self.voices[i];
            if go <= 0.30 {
                self.from[i] = p.hz;
                if (want / p.hz).ln().abs() > 1e-4 && s.dice.roll() < 0.006 {
                    p.hz = want;
                }
            } else {
                // ---- all of them on their way to the same tone
                let x = ease(0.30, 0.90, go);
                p.hz = mix(self.from[i].ln(), (d * 8.0).ln(), x).exp();
                p.glide = 0.03;
            }
            // (the nearer they come to each other the less each of them has to do: twelve on one tone are loud by themselves)
            p.loud = 0.135 * l * mix(1.0, 1.28, ease(0.0, 0.18, go)) * (1.0 - 0.40 * ease(0.20, 0.55, go)) * (1.0 - ease(0.45, 0.95, go) * 0.90) * (1.0 - quiet);
            p.open = mix(2100.0, 5200.0, ease(0.2, 1.0, open)) * mix(1.0, 0.14, ease(0.25, 0.85, go));
            p.wet = mix(1.0, 0.25, ease(0.5, 0.95, go));
            p.play(w, &mut s.dry, &mut s.wet);
            s.env[i] = (l * (0.55 + 0.45 * sin1(self.sway[i] * 3.0).abs())).min(1.0);
        }
        // ---- glass, more and more of it
        let much = ease(0.18, 0.8, open) * (1.0 - ease(0.2, 0.45, go));
        if let Some(k) = Clock::on(&self.clock, 8.0).or(self.clock.on(12.0).filter(|_| open > 0.55))
            && much > 0.02
        {
            let i = (k * 5).rem_euclid(12) as usize;
            let hz = self.voices[i].hz * if self.voices[i].hz < 400.0 { 4.0 } else { 2.0 };
            let (l, late) = (0.10 * much * s.dice.between(0.6, 1.0), s.dice.between(0.0, 0.03));
            s.put(Kind::Glass, hz, l, Stage::sky(k, 1.0, 5.0), 1.6, late);
        }
        if let Some(_k) = self.clock.on(2.0)
            && open > 0.35
        {
            s.blip(Blip::kick(d, 0.5 * ease(0.35, 0.9, open) * (1.0 - ease(0.25, 0.4, go))));
            s.env[4] = 1.0;
        }
        if go > 0.0 && !self.peak {
            self.peak = true;
            s.put(Kind::Gong, d * 2.0, 0.62, head(0.0, 0.0, 1.0), 1.4, 0.0);
            for (i, r) in ALL.iter().enumerate() {
                s.put(Kind::Bell, d * 4.0 * r, 0.095, Stage::sky(i as i64, 0.8, 4.0), 1.6, i as f32 * 0.07);
            }
        }
        let joy = ease(0.0, 0.12, go) * (1.0 - ease(0.35, 0.8, go));
        for (i, p) in self.bright.iter_mut().enumerate() {
            p.loud = [0.036, 0.021, 0.013][i] * hands * (1.0 + 1.2 * joy) * (1.0 - ease(0.3, 0.7, go));
            p.open = 1200.0 + 3600.0 * joy;
            p.play(w, &mut s.dry, &mut s.wet);
        }
        for (i, p) in self.floor.iter_mut().enumerate() {
            p.loud = [0.42, 0.22][i] * ease(0.45, 0.95, open) * (1.0 + 0.3 * joy) * (1.0 - ease(0.30, 0.75, go));
            p.play(w, &mut s.dry, &mut s.wet);
        }
        // ---- the one that is left
        self.last.swell = 0.6;
        self.last.loud = 0.10 * ease(0.70, 0.95, go) * (1.0 - ease(0.2, 1.1, t[2]));
        self.last.play(w, &mut s.dry, &mut s.wet);
    }
}

// ------------------------------------------------------------------------------------------------------------------- the worldline
/// Everything one has heard, once more, very small. Where the line closes it turns out that all of it was one song.
/// told: 0 seconds, 1 how much is drawn, 2 in which place the line is right now, 3 the light that runs, 4 the way in, 5 and 6 how high the two ends are
pub struct Line {
    d: f32,
    clock: Clock,
    thread: [Throat; 2],
    ground: Held,
    folk: Held,
    was: f32,
    chord: i64,
    pads: [Pad; 2],
    /// how many beats ago it closed
    sung: usize,
}
impl Line {
    fn new(d: f32) -> Line {
        let mut t = [Throat::new(801), Throat::new(802)];
        for (i, t) in t.iter_mut().enumerate() {
            t.glass = 0.8;
            t.wet = 1.6;
            t.open = 0.15;
            for (k, s) in t.spot.iter_mut().enumerate() {
                s.at = head(if i == 0 { -0.8 } else { 0.8 }, 0.1 * k as f32, 1.6);
            }
        }
        let mut ground = Held::new(Tone::Warm, 4, 810, 2.4, 1600.0, 0.8);
        ground.chord([2.0, 3.0, 4.0, 4.5].into_iter().map(|r| r * d));
        Line { d, clock: Clock::default(), thread: t, ground, folk: Held::new(Tone::Ah, 5, 830, 2.6, 4200.0, 1.2), was: 0.0, chord: -1, sung: 0, pads: [Pad::new(Tone::Hollow, d, 840).at(0.0, 0.4), Pad::new(Tone::Glass, d * 8.0, 841).at(0.0, 1.0)] }
    }
}
impl Score for Line {
    fn hall(&self) -> Hall {
        Hall { size: 1.4, long: 7.0, low: 1.0, dull: 4800.0, climb: 0.10, loud: 0.95 }
    }
    fn far(&self) -> f32 {
        40.0
    }
    fn tune(&self, step: i32) -> f32 {
        self.d * 2.0 * five(&GLAD, step)
    }
    fn pulse(&self) -> f32 {
        72.0
    }
    fn air(&self) -> (f32, f32) {
        (0.12, 1.0)
    }
    /// It closes, and hardly makes a sound.
    fn open(&mut self, s: &mut Stage, _much: f32) {
        s.put(Kind::Felt, self.d * 2.0, 0.17, head(0.0, -0.1, 1.0), 1.0, 0.0);
        s.put(Kind::Felt, self.d * 3.0, 0.11, head(0.1, -0.1, 1.0), 1.0, 0.05);
        s.put(Kind::Glass, self.d * 8.0, 0.05, head(0.0, 0.2, 1.0), 1.8, 0.10);
        self.sung = 0;
    }
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told) {
        let (now, head_, place, run) = (t[0], t[1], t[2], t[3]);
        // ---- a point. It beats twice, and then it goes
        // (softly: it was quiet just now, and nobody should start)
        for (at, loud) in [(1.2, 0.27), (2.4, 0.38)] {
            if self.was < at && now >= at {
                s.blip(Blip::kick(self.d * 0.5, loud));
                s.put(Kind::Glass, self.d * 8.0, 0.25 * loud, head(0.0, 0.0, 1.0), 1.8, 0.0);
            }
        }
        self.was = now;
        self.clock.go(STEP * 1.2);
        let draws = ease(3.3, 6.0, now) * (1.0 - ease(0.995, 1.0, head_));
        for (i, v) in self.thread.iter_mut().enumerate() {
            let step = (t[5 + i] * 0.42).round().clamp(-3.0, 8.0) as i32 + if i == 0 { 5 } else { 2 };
            v.want = self.d * 2.0 * five(&GLAD, step);
            v.on = draws * if i == 0 { 0.075 } else { 0.055 };
            v.play(&s.ear, &mut s.dry, &mut s.wet);
        }
        // ---- wherever the line is, one hears where it was
        let all = ease(0.96, 1.0, head_);
        let is = |p: i32| (draws * (1.0 - ease(0.35, 0.75, (place - 0.5 - p as f32).abs()))).max(all * 0.25);
        let k6 = self.clock.on(3.0);
        let k4 = self.clock.on(4.0);
        let k2 = self.clock.on(2.0);
        let k1 = self.clock.on(1.0);
        let root = [1.0, 5.0 / 6.0, 4.0 / 3.0, 3.0 / 2.0][self.chord.rem_euclid(4) as usize];
        if let Some(k) = k1 {
            if is(0) > 0.05 && k % 2 == 0 {
                s.put(Kind::Glass, self.d * [8.0, 10.0, 12.0, 9.0, 16.0][(k / 2).rem_euclid(5) as usize], 0.09 * is(0), Stage::sky(k, 0.7, 6.0), 1.6, 0.0);
            }
            if is(2) > 0.05 && k % 6 == 0 {
                let step = [0, 4, 2, 5, 3, 7][(k / 6).rem_euclid(6) as usize];
                s.whale(self.tune(step), 3.4, 0.24 * is(2), Stage::sky(k, 0.4, 14.0));
            }
            if is(4) > 0.05 {
                let m = k.rem_euclid(3);
                let hz = self.d * root * if m == 0 { 2.0 } else { [6.0, 5.0][(m - 1) as usize] };
                s.put(Kind::Felt, hz, 0.12 * is(4), head(0.2 * m as f32, 0.0, 1.0), 1.0, 0.0);
            }
            if is(6) > 0.05 {
                let step = [0, 2, 4, 1, 6, 4, 2, 8][k.rem_euclid(8) as usize];
                s.put(Kind::Harp, self.tune(step) * 2.0, 0.16 * is(6), Stage::sky(step as i64, 0.6, 5.0), 1.2, 0.0);
            }
            s.env[k.rem_euclid(16) as usize] = 1.0;
        }
        if let Some(k) = k6
            && is(1) > 0.05
            && s.dice.roll() < 0.6
        {
            let step = MOTIF[k.rem_euclid(5) as usize] + 5;
            s.put(Kind::Kalimba, self.tune(step) * 2.0, 0.10 * is(1), Stage::sky(k * 3, 0.5, 5.0), 1.2, 0.0);
        }
        if let Some(k) = k4
            && is(3) > 0.05
        {
            for j in [1usize, 2, 4] {
                let step = BARS[j][k.rem_euclid(12) as usize];
                if step != N {
                    s.put(Kind::Marimba, self.tune(step), 0.075 * is(3), City::way(j, 0.2, 7.0), 1.0, 0.0);
                }
            }
        }
        if let Some(k) = k2
            && is(5) > 0.05
        {
            for o in 0..3 {
                let n = k.rem_euclid(5) as i32 + 5 * o;
                s.put(Kind::Box, self.tune(n) * 2.0, 0.055 * is(5) * Nest::hill((n as f32 + 1.0) * 0.2, 3.0), Stage::sky(k + o as i64, 0.8, 5.0), 1.3, 0.0);
            }
        }
        // ---- and now somebody plays all of it, and one knows it
        if let Some(_k) = k1
            && head_ >= 1.0
        {
            let i = self.sung;
            self.sung += 1;
            // (two beats to breathe in, five notes, the last one is held)
            let at = [2usize, 3, 4, 6, 7].iter().position(|b| *b == i % 12);
            if let Some(n) = at {
                let hz = self.tune(MOTIF[n]) * 2.0;
                s.put(Kind::Felt, hz, [0.34, 0.30, 0.34, 0.29, 0.34][n], head(0.1, 0.0, 1.0), 1.0, 0.0);
                s.put(Kind::Felt, hz * 0.5, 0.12, head(-0.2, -0.1, 1.0), 1.0, 0.006);
                s.put(Kind::Box, hz * 2.0, 0.035, Stage::sky(n as i64, 0.8, 5.0), 1.5, 0.02);
                s.env[n * 3] = 1.0;
            }
        }
        // ---- closed: it was one line, and it is one song
        let c = self.clock.beat.div_euclid(8.0) as i64;
        if c != self.chord {
            self.chord = c;
            let r = [1.0, 5.0 / 6.0, 4.0 / 3.0, 3.0 / 2.0][c.rem_euclid(4) as usize];
            let third = if c.rem_euclid(4) == 1 { 6.0 / 5.0 } else { 5.0 / 4.0 };
            self.ground.chord([2.0, 3.0, 4.0, 4.0 * third].into_iter().map(|x| x * r * self.d));
            self.folk.chord([1.0, 1.5, 2.0, 2.0 * third, 3.0].into_iter().map(|x| x * r * self.d * if r > 1.4 { 1.0 } else { 2.0 }));
        }
        self.ground.loud = 0.05 * ease(4.0, 14.0, now) + 0.13 * ease(12.0, 34.0, now) + 0.10 * all;
        self.ground.play(w, s);
        self.folk.loud = 0.10 * is(7) + 0.24 * all;
        self.folk.play(w, s);
        self.pads[0].loud = 0.10 + 0.26 * all + 0.10 * ease(8.0, 30.0, now);
        self.pads[1].loud = 0.03 * all * (0.6 + 0.4 * sin1(run * 0.5));
        for p in &mut self.pads {
            p.play(w, &mut s.dry, &mut s.wet);
        }
    }
}
