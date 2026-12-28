//! What the music of a place is played on, and what it has to know.
use super::dsp::*;
use super::space::*;
use super::voice::*;
use super::wave::*;
use crate::game::Voice;
use glam::Vec3;

/// What a place tells its music: numbers whose meaning only the two of them know.
pub type Told = [f32; 16];

/// So many things ring at once.
const MOST: usize = 56;

/// Everybody who plays in one place. What has been struck there rings there, also when one has left.
pub struct Stage {
    pub dry: Pairs,
    pub wet: Pairs,
    pings: Vec<Ping>,
    blips: Vec<Blip>,
    whales: Vec<Whale>,
    /// sixteen lights that go with the music
    pub env: [f32; 16],
    pub dice: Dice,
    pub ear: Ear,
    n: u32,
}
impl Stage {
    pub fn new(ear: Ear, seed: u32) -> Stage {
        Stage { dry: [[0.0; 2]; BLOCK], wet: [[0.0; 2]; BLOCK], pings: Vec::with_capacity(64), blips: Vec::with_capacity(32), whales: Vec::with_capacity(8), env: [0.0; 16], dice: Dice(seed | 1), ear, n: 0 }
    }
    pub fn begin(&mut self) {
        self.dry = [[0.0; 2]; BLOCK];
        self.wet = [[0.0; 2]; BLOCK];
        for e in &mut self.env {
            *e *= 1.0 - STEP * 3.4;
        }
    }
    pub fn hit(&mut self, kind: Kind, hz: f32, loud: f32, at: Where) {
        self.put(kind, hz, loud, at, 1.0, 0.0);
    }
    /// `wet`: how much of it goes into the place; `later`: in how many seconds
    pub fn put(&mut self, kind: Kind, hz: f32, loud: f32, at: Where, wet: f32, later: f32) {
        if !(25.0..12_000.0).contains(&hz) || loud < 0.002 {
            return;
        }
        if self.pings.iter().filter(|p| !p.leaving()).count() >= MOST {
            // nobody misses the quietest one
            if let Some(p) = self.pings.iter_mut().filter(|p| !p.leaving()).min_by(|a, b| a.loud().total_cmp(&b.loud())) {
                p.leave();
            }
        }
        self.n += 1;
        self.pings.push(Ping::new(kind, hz, loud, at, self.n).wet(wet).later(later));
    }
    pub fn blip(&mut self, b: Blip) {
        if self.blips.len() < 32 {
            self.blips.push(b);
        }
    }
    pub fn whale(&mut self, hz: f32, long: f32, loud: f32, at: Where) {
        if self.whales.len() < 6 {
            self.n += 1;
            self.whales.push(Whale::new(hz, long, loud, at, self.n));
        }
    }
    /// A direction somewhere around, higher than the ground, always the same one for the same number.
    pub fn sky(k: i64, high: f32, far: f32) -> Where {
        let mut d = Dice((k as u32).wrapping_mul(747_796_405) | 1);
        d.raw();
        let a = d.roll();
        Where::Sky(Vec3::new(sin1(a), high * d.between(-0.2, 1.0), sin1(a + 0.25)) * far)
    }
    /// One has gone through an opening: what still rings keeps its place around the head.
    pub fn hold(&mut self) {
        let e = self.ear;
        let f = |s: &mut Spot| s.at = Where::Head(s.at.seen(&e));
        self.pings.iter_mut().for_each(|p| f(&mut p.spot));
        self.blips.iter_mut().for_each(|p| f(&mut p.spot));
        self.whales.iter_mut().for_each(|p| f(&mut p.spot));
    }
    pub fn play(&mut self) {
        let (e, dry, wet) = (self.ear, &mut self.dry, &mut self.wet);
        self.pings.retain_mut(|p| p.play(&e, dry, wet));
        self.blips.retain_mut(|p| p.play(&e, dry, wet));
        self.whales.retain_mut(|p| p.play(&e, dry, wet));
    }
    pub fn busy(&self) -> usize {
        self.pings.len() + self.blips.len() + self.whales.len()
    }
}
/// The music of a place.
pub trait Score: Send {
    fn hall(&self) -> Hall;
    /// At this distance everything is half as loud.
    fn far(&self) -> f32 {
        12.0
    }
    /// How high a step of the scale is, in hertz.
    fn tune(&self, step: i32) -> f32;
    fn play(&mut self, s: &mut Stage, w: &Waves, t: &Told);
    /// Beats in a minute, for everything that wants to move along.
    fn pulse(&self) -> f32 {
        60.0
    }
    /// How much the air one flies through is heard, and how dull it is (water).
    fn air(&self) -> (f32, f32) {
        (1.0, 1.0)
    }
    /// Somebody in this place plays a note.
    fn note(&mut self, s: &mut Stage, step: i32, loud: f32, at: Vec3, voice: Voice) {
        let hz = self.tune(step);
        let at = Where::At(at);
        match voice {
            Voice::Bell => s.hit(Kind::Bell, hz * 2.0, loud * 0.5, at),
            Voice::Pluck => s.hit(Kind::Harp, hz * 2.0, loud * 0.6, at),
            Voice::Low => s.whale(hz, 3.2, loud * 0.7, at),
            Voice::Glass => s.hit(Kind::Glass, hz * 2.0, loud * 0.4, at),
            Voice::Guide => {
                s.put(Kind::Vibes, hz, loud * 0.24, at, 1.4, 0.0);
                s.put(Kind::Glass, hz * 2.0, loud * 0.05, at, 1.6, 0.0);
            }
        }
    }
    /// Something opens: 0..1 how large it is.
    fn open(&mut self, s: &mut Stage, much: f32) {
        let n = (3.0 + 3.0 * much) as i32;
        for k in 0..n {
            let at = Stage::sky(k as i64 * 3 + 1, 0.6, 3.0);
            s.put(Kind::Harp, self.tune(k) * 2.0, 0.05 + 0.06 * much, at, 1.6, k as f32 * 0.15);
        }
        s.put(Kind::Gong, self.tune(0), 0.18 * much, Where::Head(Vec3::new(0.0, 0.0, 1.0)), 1.5, 0.0);
    }
    /// One has just come in through an opening.
    fn enter(&mut self, _s: &mut Stage) {}
}
/// Steps of a scale of five.
pub fn five(scale: &[f32; 5], step: i32) -> f32 {
    scale[step.rem_euclid(5) as usize] * (step.div_euclid(5) as f32).exp2()
}
/// A chord that is held, and changes into the next one without anybody hearing when.
pub struct Held {
    pads: [Vec<Pad>; 2],
    /// how many of them have something to sing
    used: [usize; 2],
    on: usize,
    pub loud: f32,
}
impl Held {
    pub fn new(tone: Tone, n: usize, seed: u32, swell: f32, open: f32, wet: f32) -> Held {
        let one = |b: usize| {
            (0..n)
                .map(|i| {
                    // (the lowest one in the middle, the others to the sides by turns)
                    let side = if i == 0 { 0.0 } else { (0.35 + 0.55 * i as f32 / n as f32) * if i % 2 == 0 { 1.0 } else { -1.0 } };
                    let mut p = Pad::new(tone, 220.0, seed + (b * 31 + i) as u32 * 7 + 1).at(side, wet);
                    (p.swell, p.open) = (swell, open);
                    p
                })
                .collect::<Vec<_>>()
        };
        Held { pads: [one(0), one(1)], used: [0; 2], on: 0, loud: 1.0 }
    }
    pub fn chord(&mut self, hz: impl Iterator<Item = f32>) {
        self.on ^= 1;
        let mut n = 0;
        for (p, h) in self.pads[self.on].iter_mut().zip(hz) {
            p.jump(h);
            n += 1;
        }
        self.used[self.on] = n;
    }
    /// All of them this much higher from now on.
    pub fn bend(&mut self, by: f32) {
        self.pads.iter_mut().flatten().for_each(|p| p.hz *= by);
    }
    pub fn open(&mut self, hz: f32) {
        self.pads.iter_mut().flatten().for_each(|p| p.open = hz);
    }
    pub fn play(&mut self, w: &Waves, s: &mut Stage) {
        for b in 0..2 {
            let n = self.used[b];
            for (i, p) in self.pads[b].iter_mut().enumerate() {
                p.loud = if b == self.on && i < n { self.loud / (n as f32).sqrt() } else { 0.0 };
                p.play(w, &mut s.dry, &mut s.wet);
            }
        }
    }
}
