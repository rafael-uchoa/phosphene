//! One's own voice. Holding the button sings; looking up makes it higher. Every note sends out a ring of light.
use super::{Cue, Voice, lch};
use crate::gfx::Frame;
use glam::{Vec3, Vec4};

/// Do, mi, la, mi, and do again: it is everywhere. In the first place one hears only the beginning of it, and in each one a bit more.
pub const MOTIF: [i32; 5] = [0, 2, 4, 2, 7];

/// A ring of light that runs outwards.
#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub at: Vec3,
    pub age: f32,
    pub strong: f32,
    pub hue: f32,
    pub speed: f32,
    pub wide: f32,
}
impl Pulse {
    pub fn reach(&self) -> f32 {
        self.age * self.speed
    }
    /// It has just passed this place.
    pub fn hits(&self, p: Vec3, dt: f32) -> bool {
        let d = (p - self.at).length();
        let r = self.reach();
        d <= r && d > r - self.speed * dt
    }
    pub fn power(&self) -> f32 {
        self.strong * (self.age * 11.0).min(1.0) * (-self.age * 0.9).exp() * (1.0 - self.age / 6.0).max(0.0)
    }
}
pub fn paint(pulses: &[Pulse], f: &mut Frame) {
    // (the weakest are not worth the work)
    for (i, p) in pulses.iter().rev().filter(|p| p.power() > 0.004).take(8).enumerate() {
        f.pulse[i] = p.at.extend(p.age);
        f.pulse_c[i] = Vec4::new(p.power(), p.hue, p.speed, p.wide * (1.0 + p.age * 0.35));
        f.pulse_l[i] = (lch(0.8, 0.17, p.hue) * p.power()).extend(p.reach());
    }
}
/// The steps of a scale have colours, the same in every place.
pub fn hue_of(step: i32) -> f32 {
    0.62 + step as f32 * 0.137
}
#[derive(Clone, Copy, Debug)]
pub struct Sung {
    pub step: i32,
    /// when it began, seconds since the game began
    pub at: f32,
    pub long: f32,
}
/// What the player sings, and what the guide makes of it.
#[derive(Default)]
pub struct Song {
    held: f32,
    last: Option<i32>,
    since: f32,
    /// what has been sung lately
    pub phrase: Vec<Sung>,
    quiet: f32,
    /// seconds until it calls
    call: f32,
    /// what the guide will answer: when, which step
    pub answer: Vec<(f32, i32)>,
}
impl Song {
    /// `pitch`: how high one looks, -1..1. Says which step was newly sung.
    pub fn tick(&mut self, dt: f32, now: f32, on: bool, pitch: f32, at: Vec3, pulses: &mut Vec<Pulse>, cues: &mut Vec<Cue>) -> Option<i32> {
        self.quiet += dt;
        if !on {
            self.held = 0.0;
            self.last = None;
            // when one falls silent, the guide says it back, in its own way
            if self.quiet > 0.55 && !self.phrase.is_empty() {
                let first = self.phrase[0].at;
                let n = self.phrase.len().min(8);
                let from = self.phrase.len() - n;
                let first = self.phrase.get(from).map_or(first, |s| s.at);
                self.answer = self.phrase[from..].iter().map(|s| (now + 0.05 + (s.at - first).min(4.0), s.step)).collect();
                self.phrase.clear();
            }
            return None;
        }
        self.quiet = 0.0;
        self.held += dt;
        self.since += dt;
        // (a little play between two steps, so that it does not tremble there)
        let want = pitch * 6.5 + 3.0;
        let step = match self.last {
            Some(l) if (want - l as f32).abs() < 0.72 => l,
            _ => want.round() as i32,
        };
        let new = self.last != Some(step);
        if new || self.since > 0.42 {
            pulses.push(Pulse { at, age: 0.0, strong: if new { 1.0 } else { 0.45 }, hue: hue_of(step), speed: 17.0, wide: 0.7 });
            self.since = 0.0;
        }
        if new {
            self.last = Some(step);
            self.phrase.push(Sung { step, at: now, long: 0.0 });
            if self.phrase.len() > 16 {
                self.phrase.remove(0);
            }
            cues.push(Cue::Note { step, loud: 0.0, at, voice: Voice::Glass });
            return Some(step);
        }
        if let Some(s) = self.phrase.last_mut() {
            s.long += dt;
        }
        None
    }
    /// The step that is held right now.
    pub fn voice(&self) -> Option<i32> {
        self.last
    }
    /// The other one begins by itself, when it has been quiet for long enough.
    pub fn call(&mut self, dt: f32, now: f32, notes: usize) {
        self.call -= dt;
        if self.quiet < 7.0 {
            self.call = self.call.max(6.0);
        }
        if self.call < 0.0 && self.answer.is_empty() {
            self.call = 21.0;
            self.answer = (0..notes.min(5)).map(|i| (now + 0.46 * i as f32, MOTIF[i])).collect();
        }
    }
    /// The next step the guide wants to sing now.
    pub fn due(&mut self, now: f32) -> Option<i32> {
        let i = self.answer.iter().position(|a| a.0 <= now)?;
        Some(self.answer.remove(i).1)
    }
}
