//! The other light. It knows the way, it is never in a hurry, and it is always glad when one sings.
use super::*;
use glam::Vec4;

pub struct Guide {
    pub at: Vec3,
    vel: Vec3,
    /// where it would like to be
    pub goal: Vec3,
    pub hue: f32,
    /// calm .. beside itself with joy
    pub mood: f32,
    /// how loudly it sings right now
    pub voice: f32,
    /// (of its voice and of its mood: what a note has set off, and what is still to come)
    owed: [f32; 2],
    /// how much of it is there at all
    pub shine: f32,
    pub glow: f32,
    pub size: f32,
    /// how large it would like to be here
    pub wide: f32,
    was: Vec3,
    t: f32,
    pub spin: f32,
}
impl Guide {
    pub fn new() -> Guide {
        Guide { at: Vec3::ZERO, vel: Vec3::ZERO, goal: Vec3::ZERO, hue: 0.16, mood: 0.2, voice: 0.0, owed: [0.0; 2], shine: 0.0, glow: 0.0, size: 0.75, wide: 0.75, was: Vec3::ZERO, t: 0.0, spin: 0.0 }
    }
    pub fn put(&mut self, at: Vec3) {
        (self.at, self.was, self.goal, self.vel) = (at, at, at, Vec3::ZERO);
    }
    pub fn tick(&mut self, dt: f32) {
        self.was = self.at;
        self.t += dt;
        let t = self.t;
        // never still: it dances around the spot it means
        let dance = Vec3::new((t * 0.9).sin() + 0.5 * (t * 2.3).sin(), 0.8 * (t * 1.27 + 1.0).sin(), (t * 0.71 + 2.0).cos()) * (0.28 + 0.5 * self.mood) * (self.size / 0.75);
        let to = self.goal + dance - self.at;
        // a soft spring, and no faster than one can follow with the eyes
        let k = 2.6;
        let acc = to * k * k - self.vel * 2.0 * k;
        self.vel += acc.clamp_length_max(90.0) * dt;
        self.vel = self.vel.clamp_length_max(26.0);
        self.at += self.vel * dt;
        self.voice = near(self.voice, 0.0, 3.2, dt);
        swell(&mut self.voice, &mut self.owed[0], dt);
        self.glow = near(self.glow, self.shine, 1.6, dt);
        self.mood = near(self.mood, 0.2, 0.35, dt);
        swell(&mut self.mood, &mut self.owed[1], dt);
        self.spin += dt * (0.2 + self.mood * 1.5 + self.voice * 2.0);
    }
    pub fn sing(&mut self, step: i32, pulses: &mut Vec<Pulse>, cues: &mut Vec<Cue>) {
        self.owed = [1.0 - self.voice, (self.owed[1] + 0.18).min(1.0 - self.mood)];
        pulses.push(Pulse { at: self.at, age: 0.0, strong: 0.9, hue: sing::hue_of(step), speed: 17.0, wide: 0.7 });
        cues.push(Cue::Note { step: step + 5, loud: 0.8, at: self.at, voice: Voice::Guide });
    }
    pub fn paint(&self, f: &mut Frame) {
        f.guide[0] = self.at.extend(self.size);
        f.guide[1] = Vec4::new(self.hue, self.mood, self.voice, self.glow);
        f.guide[2] = self.was.extend(0.0);
    }
    /// As one sees it from there. (Whoever comes very close to it finds it smaller: it folds itself up, and never covers everything)
    pub fn mote(&self, eye: Vec3) -> Mote {
        let near_ = 0.34 * (self.at - eye).length().max(0.25 * self.size);
        let size = (self.size.powi(-3) + near_.powi(-3)).powf(-1.0 / 3.0);
        Mote { at: self.at, size: size * (1.0 + 0.25 * self.voice), col: Vec3::new(self.hue, self.glow, 0.0), kind: 2.0, seed: 1.0, mood: self.mood, voice: self.voice, turn: self.spin }
    }
    pub fn grow(&mut self, f: f32) {
        self.at *= f;
        self.was *= f;
        self.goal *= f;
        self.vel *= f;
        self.size *= f;
    }
    /// It comes along with whoever goes through, and stays where they see it: just as far away, and in the same direction. (A ball throws
    /// everything back. Seen from its middle and not from the eye, the light would leap aside)
    pub fn through(&mut self, g: &Gate, d: &Door, eye: Vec3) {
        let at = g.seen(d, eye, self.at);
        (self.at, self.was, self.goal) = (at, at, at);
        self.vel = g.carry(d, eye).1 * self.vel * g.scale;
        self.size *= g.scale;
    }
}
