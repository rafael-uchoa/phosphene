//! Where everything comes together: the place one is in, the one behind the next opening, two voices, the air.
use super::dsp::*;
use super::scores::{self, MOTIF};
use super::space::*;
use super::stage::*;
use super::voice::*;
use super::wave::*;
use crate::game::{Cue, Voice};
use glam::{Quat, Vec3};
use std::sync::Arc;

/// A place, for the ears.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    /// a number no other place has, not even the same one later on
    pub id: u32,
    pub place: u8,
    pub told: Told,
    /// where whoever listens is, in the numbers of that place
    pub at: Vec3,
    pub rot: Quat,
}
/// Everything the music has to know about this moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    pub here: Scene,
    /// a place one hears through an opening: how much of it, and from where (as seen from the head)
    pub there: Option<(Scene, f32, Vec3)>,
    pub guide: Vec3,
    pub glow: f32,
    pub mood: f32,
    /// the step one holds right now, and how high one looks
    pub sung: Option<i32>,
    pub look: f32,
    pub speed: f32,
    pub still: f32,
    /// the eyes are shut
    pub lids: f32,
    /// so many times round
    pub round: u32,
    /// 1: nobody plays right now
    pub pause: f32,
    pub loud: f32,
}
struct Act {
    id: u32,
    place: u8,
    told: Told,
    score: Box<dyn Score>,
    stage: Stage,
    echo: Echo,
    gain: f32,
    goal: f32,
    /// behind an opening everything is duller, and comes from there
    veil: f32,
    to_veil: f32,
    side: f32,
    dull: [[Soft; 2]; 2],
    /// the voices and the air sound in this one: 0..1
    near: f32,
}
pub struct Desk {
    waves: Arc<Waves>,
    acts: Vec<Act>,
    h: Heard,
    me: Throat,
    other: Throat,
    /// how long the other one still holds its note
    other_on: f32,
    hum: [f32; 3],
    hum_spot: Spot,
    hum_step: usize,
    hum_next: f32,
    hum_rest: f32,
    hum_on: f32,
    hum_hz: f32,
    air: [Pink; 2],
    air_f: [Svf; 2],
    speed: f32,
    gust: f32,
    gust_f: [Svf; 2],
    /// the whole picture sways when one has been still for long
    past: Vec<[f32; 2]>,
    i: usize,
    sway: f32,
    still: f32,
    shut: [[Soft; 2]; 2],
    shut_at: f32,
    lid: Lid,
    dc: [Soft; 2],
    volume: f32,
    pub env: [f32; 16],
    pub beat: f64,
    taps: Vec<(u8, f32)>,
}
impl Desk {
    pub fn new(waves: Arc<Waves>) -> Desk {
        let mut me = Throat::new(3);
        me.spot[0].at = Where::Head(Vec3::new(-0.35, -0.1, 0.6));
        me.spot[1].at = Where::Head(Vec3::new(0.35, -0.1, 0.6));
        let mut other = Throat::new(5);
        (other.glass, other.wet, other.open) = (0.25, 1.4, 0.45);
        Desk {
            waves,
            acts: vec![],
            h: Heard { loud: 1.0, ..Default::default() },
            me,
            other,
            other_on: 0.0,
            hum: [0.0; 3],
            hum_spot: Spot::new(Where::At(Vec3::ZERO)),
            hum_step: 0,
            hum_next: 0.0,
            hum_rest: 0.0,
            hum_on: 0.0,
            hum_hz: 440.0,
            air: [Pink::new(301), Pink::new(302)],
            air_f: Default::default(),
            speed: 0.0,
            gust: 9.0,
            gust_f: Default::default(),
            past: vec![[0.0; 2]; 4096],
            i: 0,
            sway: 0.0,
            still: 0.0,
            shut: Default::default(),
            shut_at: 0.0,
            lid: Lid::new(),
            dc: Default::default(),
            volume: 0.0,
            env: [0.0; 16],
            beat: 0.0,
            taps: vec![],
        }
    }
    /// The same music from the beginning, after something has broken.
    pub fn again(&self) -> Desk {
        let mut d = Desk::new(self.waves.clone());
        (d.h, d.beat) = (self.h, self.beat);
        d
    }
    fn act(&mut self, s: &Scene, round: u32) -> usize {
        if let Some(i) = self.acts.iter().position(|a| a.id == s.id) {
            return i;
        }
        let d = scores::D * scores::ROUND.powi((round % 28) as i32);
        let score = scores::make(s.place, d);
        let ear = Ear { at: s.at, rot: s.rot, far: score.far() };
        self.acts.push(Act { id: s.id, place: s.place, told: s.told, echo: Echo::new(score.hall()), stage: Stage::new(ear, s.id * 977 + 5), score, gain: 0.0, goal: 0.0, veil: 0.0, to_veil: 0.0, side: 0.0, dull: Default::default(), near: 0.0 });
        self.acts.len() - 1
    }
    /// What has happened since the last time.
    pub fn hear(&mut self, h: Heard, cues: &[Cue]) {
        let was = self.h.here.id;
        self.h = h;
        for a in &mut self.acts {
            a.goal = 0.0;
        }
        let i = self.act(&h.here, h.round);
        {
            let a = &mut self.acts[i];
            (a.goal, a.to_veil, a.side) = (1.0, 1.0, 0.0);
            a.told = h.here.told;
            (a.stage.ear.at, a.stage.ear.rot) = (h.here.at, h.here.rot);
        }
        if let Some((s, much, at)) = &h.there {
            let i = self.act(s, h.round);
            let a = &mut self.acts[i];
            (a.goal, a.to_veil) = (0.75 * much, 0.15 + 0.6 * much * much);
            a.side = at.x / (at.length() + 0.5);
            a.told = s.told;
            (a.stage.ear.at, a.stage.ear.rot) = (s.at, s.rot);
        }
        if was != h.here.id {
            for a in self.acts.iter_mut().filter(|a| a.id == was) {
                a.stage.hold();
            }
        }
        let i = self.acts.iter().position(|a| a.id == h.here.id).unwrap_or(0);
        for c in cues {
            let a = &mut self.acts[i];
            match *c {
                Cue::Note { step, voice: Voice::Glass, loud: 0.0, .. } => {
                    let hz = a.score.tune(step) * 2.0;
                    a.stage.put(Kind::Glass, hz, 0.075, Where::Head(Vec3::new(0.0, 0.1, 0.8)), 1.4, 0.0);
                }
                Cue::Note { step, loud, at, voice } => {
                    a.score.note(&mut a.stage, step, loud, at, voice);
                    if voice == Voice::Guide {
                        // (it does not have to reach the note where it was sung: up there it would mew)
                        let hz = a.score.tune(step);
                        self.other.want = if hz > 520.0 { hz * 0.5 } else { hz };
                        self.other_on = 0.42;
                    }
                }
                Cue::Open(x) => a.score.open(&mut a.stage, x),
                Cue::Pass => {
                    // (into the last place one comes as if one had been there all the time)
                    if a.place < 9 {
                        self.gust = 0.0;
                    }
                    a.score.enter(&mut a.stage);
                }
                Cue::Tap(k) => self.taps.push((k, 0.0)),
            }
        }
    }
    pub fn busy(&self) -> (usize, usize) {
        (self.acts.len(), self.acts.iter().map(|a| a.stage.busy()).sum())
    }
    /// So many pairs of samples, a multiple of `BLOCK`.
    pub fn render(&mut self, out: &mut [f32]) {
        for o in out.chunks_exact_mut(BLOCK * 2) {
            let b = self.block();
            for (o, v) in o.chunks_exact_mut(2).zip(b) {
                (o[0], o[1]) = (v[0], v[1]);
            }
        }
    }
    fn block(&mut self) -> Pairs {
        let mut sum: Pairs = [[0.0; 2]; BLOCK];
        // (what goes along with one from place to place: it must not be as loud as the place just happens to be)
        let mut close: Pairs = [[0.0; 2]; BLOCK];
        let h = self.h;
        let here = self.acts.iter().position(|a| a.id == h.here.id);
        // ---- two voices, and the air: they belong to the place one is in
        if let Some(i) = here {
            let a = &mut self.acts[i];
            a.stage.begin();
            let (dry, wet, ear) = (&mut sum, &mut close, a.stage.ear);
            self.me.on = if h.sung.is_some() { 0.30 * (1.0 - h.pause) } else { 0.0 };
            if let Some(s) = h.sung {
                self.me.want = a.score.tune(s);
            }
            self.me.open = 0.5 + 0.45 * h.look;
            self.me.play(&ear, dry, wet);
            self.other_on -= STEP;
            self.other.on = if self.other_on > 0.0 { 0.16 } else { 0.0 };
            for (k, s) in self.other.spot.iter_mut().enumerate() {
                s.at = Where::At(h.guide + Vec3::new(0.0, 0.2 * k as f32, 0.0));
            }
            self.other.play(&ear, dry, wet);
            // ---- it hums to itself, a tone and then nothing for a while: one knows where it is, even with one's eyes shut
            self.hum_next -= STEP;
            if self.hum_next < 0.0 {
                self.hum_step += 1;
                self.hum_next = [3.6, 2.4, 5.2, 2.8, 7.0][self.hum_step % 5];
                self.hum_rest = self.hum_next * 0.45;
            }
            let sings = if self.hum_next > self.hum_rest { 1.0 } else { 0.0 };
            self.hum_on += (sings - self.hum_on) * pace_block(if sings > self.hum_on { 0.35 } else { 0.6 });
            let want = a.score.tune(MOTIF[self.hum_step % 5] + 5);
            // (from one tone to the next while nobody hears it)
            self.hum_hz *= (want / self.hum_hz).powf(pace_block(if self.hum_on < 0.05 { 0.01 } else { 0.25 }));
            self.hum_spot.at = Where::At(h.guide);
            self.hum_spot.aim(&ear);
            let mut m = [0.0f32; BLOCK];
            // (whoever is close to it needs no sign from it)
            let far = (h.guide - ear.at).length() / ear.far;
            let l = 0.017 * self.hum_on * h.glow.min(1.0) * (1.0 - h.pause) * mix(0.30, 1.0, ease(0.10, 0.70, far));
            if l > 1e-5 {
                self.hum[2] = (self.hum[2] + STEP * (1.2 + 1.8 * h.mood)).fract();
                let tremble = 0.88 + 0.12 * sin1(self.hum[2]);
                for v in &mut m {
                    self.hum[0] = (self.hum[0] + self.hum_hz / RATE).fract();
                    self.hum[1] = (self.hum[1] + self.hum_hz * 2.004 / RATE).fract();
                    *v = (sin1(self.hum[0]) + 0.22 * sin1(self.hum[1])) * l * tremble;
                }
            }
            self.hum_spot.play(&m, dry, wet, 1.6);
            // ---- what one flies through
            let (much, bright) = a.score.air();
            self.speed += (h.speed - self.speed) * pace_block(0.25);
            let v = (self.speed / 8.0).clamp(0.0, 2.0);
            let c = Cut::new((160.0 + 620.0 * v) * bright.clamp(0.2, 1.5), 0.9);
            let l = 0.030 * v.powf(1.4) * much * (1.0 - h.pause);
            self.gust += STEP;
            let g = 0.060 * ease(0.0, 0.45, self.gust) * (1.0 - ease(0.45, 2.8, self.gust)).powi(2);
            let gc = Cut::new(180.0 + 760.0 * ease(0.0, 0.6, self.gust) * (1.0 - 0.8 * ease(0.6, 2.2, self.gust)), 0.7);
            if l > 1e-5 || g > 1e-5 {
                for i in 0..BLOCK {
                    for e in 0..2 {
                        let n = self.air[e].next();
                        let x = self.air_f[e].band(&c, n) * l;
                        let y = self.gust_f[e].band(&gc, n) * g;
                        dry[i][e] += x + y;
                        wet[i][e] += y * 0.6;
                    }
                }
            }
            for (k, t) in &mut self.taps {
                if *t == 0.0 {
                    let hz = a.score.tune(match k { 0 => 10, 1 => 12, _ => 7 }) * 2.0;
                    a.stage.put(if *k == 0 { Kind::Box } else { Kind::Glass }, hz, if *k == 0 { 0.035 } else { 0.10 }, Where::Head(Vec3::new(0.0, 0.0, 1.0)), 0.7, 0.0);
                }
                *t += STEP;
            }
            self.taps.retain(|t| t.1 < STEP * 0.5);
        }
        // ---- the places
        for a in &mut self.acts {
            let on = h.here.id == a.id;
            if !on {
                a.stage.begin();
            }
            let was = a.gain;
            a.gain += (a.goal - a.gain) * pace_block(if a.goal > a.gain { 0.9 } else { 1.0 });
            a.veil += (a.to_veil - a.veil) * pace_block(0.5);
            if a.gain > 1e-3 {
                a.score.play(&mut a.stage, &self.waves, &a.told);
            }
            a.stage.play();
            let near = a.near;
            a.near += (if on { 1.0 } else { 0.0 } - a.near) * pace_block(0.06);
            for i in 0..BLOCK {
                let t = i as f32 / BLOCK as f32;
                let (g, n) = (mix(was, a.gain, t), mix(near, a.near, t));
                for e in 0..2 {
                    a.stage.wet[i][e] = a.stage.wet[i][e] * g + close[i][e] * n;
                    a.stage.dry[i][e] *= g;
                }
            }
            let (dry, wet) = (&mut a.stage.dry, &a.stage.wet);
            a.echo.play(wet, dry);
            let k = Soft::at(320.0 * 70f32.powf(a.veil));
            let bare = ease(0.80, 1.0, a.veil);
            let pan = [1.0 - 0.7 * a.side.max(0.0) * (1.0 - a.veil), 1.0 + 0.7 * a.side.min(0.0) * (1.0 - a.veil)];
            for i in 0..BLOCK {
                for e in 0..2 {
                    let mut v = a.stage.dry[i][e];
                    let d = a.dull[e][0].low(k, v);
                    let d = a.dull[e][1].low(k, d) * pan[e];
                    v = mix(d, v, bare);
                    sum[i][e] += v;
                }
            }
        }
        self.acts.retain(|a| a.goal > 0.0 || a.gain > 1e-3 || a.echo.alive > 2e-4);
        // ---- what the eyes get to know of it
        if let Some(a) = self.acts.iter().find(|a| a.id == h.here.id) {
            for i in 0..16 {
                let v = a.stage.env[i].min(1.0);
                // (the eye does not notice that it is a little late. It would notice a light that is there from one picture to the next)
                self.env[i] += (v - self.env[i]) * pace_block(if v > self.env[i] { 0.045 } else { 0.05 });
            }
            self.beat += (STEP * a.score.pulse() / 60.0) as f64;
        }
        self.end(&mut sum);
        sum
    }
    fn end(&mut self, x: &mut Pairs) {
        let h = self.h;
        self.still += (h.still - self.still) * pace_block(if h.still > self.still { 1.5 } else { 0.4 });
        let m = 0.55 * ease(0.15, 1.0, self.still);
        self.sway = (self.sway + STEP * 0.11).fract();
        let (d1, d2) = (620.0 + 340.0 * sin1(self.sway) * m, 910.0 + 420.0 * sin1(self.sway * 2.0 + 0.3) * m);
        self.shut_at += (h.lids.max(h.pause * 0.75) - self.shut_at) * pace_block(0.35);
        let open = 1.0 - ease(0.0, 0.05, self.shut_at);
        let k = Soft::at(20_000.0 * 0.028f32.powf(self.shut_at));
        let vol = self.volume;
        self.volume += (h.loud * (1.0 - 0.55 * h.pause) - self.volume) * pace_block(0.12);
        let kd = Soft::at(18.0);
        for i in 0..BLOCK {
            let mut v = x[i];
            // two moments of the same, one on each side, drifting apart
            let at = |d: f32, e: usize, s: &Desk| {
                let n = d as usize;
                let f = d - n as f32;
                let (a, b) = (s.past[(s.i + 4096 - n) & 4095][e], s.past[(s.i + 4095 - n) & 4095][e]);
                a + (b - a) * f
            };
            let (a, b) = (at(d1, 1, self), at(d2, 0, self));
            self.past[self.i & 4095] = [v[0] + 0.35 * m * b, v[1] + 0.35 * m * a];
            self.i += 1;
            v = [v[0] * (1.0 - 0.4 * m) + a * m, v[1] * (1.0 - 0.4 * m) + b * m];
            let g = mix(vol, self.volume, i as f32 / BLOCK as f32);
            for e in 0..2 {
                let d = self.shut[e][0].low(k, v[e]);
                v[e] = mix(self.shut[e][1].low(k, d), v[e], open);
                x[i][e] = self.dc[e].high(kd, v[e]) * g;
            }
        }
        self.lid.play(x);
    }
}
