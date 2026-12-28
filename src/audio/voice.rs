//! Everybody who can sing here, and everything one can strike.
use super::dsp::*;
use super::space::*;
use super::wave::*;

const MOST: usize = 16;

/// Things to strike or pluck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// tongues of metal on a box of wood
    Kalimba,
    /// bars of wood
    Marimba,
    /// bars of metal, slowly trembling
    Vibes,
    /// a comb and a cylinder
    Box,
    Bell,
    /// the rim of a glass, struck
    Glass,
    /// a gong, struck softly
    Gong,
    /// a piano with felt between its hammers and its strings
    Felt,
    /// a string, plucked
    Harp,
    /// short and dry: wood, bone, a tongue
    Tick,
    /// a skin
    Skin,
}
/// ratio, loudness, seconds until it is hardly there
type Part = (f32, f32, f32);
/// Those one can hear, and so many at most. (No memory is asked for: whoever strikes something is in a hurry)
struct Parts {
    l: [Part; MOST],
    n: usize,
    hz: f32,
}
impl Parts {
    fn push(&mut self, p: Part) {
        if self.hz * p.0 < 17_000.0 && self.n < MOST {
            self.l[self.n] = p;
            self.n += 1;
        }
    }
    fn extend<const N: usize>(&mut self, l: [Part; N]) {
        l.into_iter().for_each(|p| self.push(p));
    }
}
fn parts(kind: Kind, hz: f32, hard: f32, d: &mut Dice, o: &mut Parts) -> (f32, f32) {
    // (what is higher dies sooner)
    let h = (220.0 / hz).powf(0.45).clamp(0.35, 2.4);
    let b = |a: f32, k: f32| a * hard.powf(k);
    // -> how quickly it begins, how much one hears of the blow itself
    match kind {
        Kind::Kalimba => {
            o.extend([(1.0, 1.0, 1.7 * h), (1.0021, 0.35, 2.4 * h), (2.0, 0.09, 0.8 * h), (5.41, b(0.22, 0.8), 0.24 * h), (6.27, b(0.10, 0.8), 0.20 * h), (11.3, b(0.05, 1.2), 0.07 * h)]);
            (0.0012, 0.10)
        }
        Kind::Marimba => {
            o.extend([(1.0, 1.0, 0.85 * h), (3.94, b(0.24, 0.8), 0.22 * h), (9.6, b(0.10, 1.2), 0.07 * h), (16.2, b(0.04, 1.4), 0.03)]);
            (0.0015, 0.12)
        }
        Kind::Vibes => {
            o.extend([(1.0, 1.0, 5.2 * h), (1.0009, 0.5, 6.0 * h), (4.0, b(0.18, 0.8), 1.7 * h), (10.1, b(0.06, 1.2), 0.4 * h)]);
            (0.0018, 0.05)
        }
        Kind::Box => {
            o.extend([(1.0, 1.0, 2.4 * h), (1.0013, 0.4, 2.0 * h), (2.003, 0.22, 1.2 * h), (3.01, 0.12, 0.8 * h), (5.96, b(0.14, 0.7), 0.35 * h), (9.4, b(0.05, 1.0), 0.12)]);
            (0.0008, 0.05)
        }
        Kind::Bell => {
            o.extend([(0.5, 0.30, 7.5 * h), (1.0, 0.85, 6.0 * h), (1.003, 0.35, 6.6 * h), (1.188, b(0.36, 0.3), 3.6 * h), (1.53, b(0.16, 0.4), 2.6 * h), (2.0, b(0.42, 0.4), 2.6 * h), (2.52, b(0.17, 0.6), 1.6 * h), (2.67, b(0.15, 0.6), 1.5 * h), (3.01, b(0.13, 0.8), 1.2 * h), (4.12, b(0.10, 1.0), 0.8 * h), (5.44, b(0.06, 1.2), 0.5 * h)]);
            (0.0016, 0.03)
        }
        Kind::Glass => {
            let beat = 1.0 + d.between(0.4, 0.9) / hz;
            o.extend([(1.0, 0.8, 5.0 * h), (beat, 0.6, 5.6 * h), (2.32, b(0.16, 0.4), 2.2 * h), (4.25, b(0.09, 0.7), 0.9 * h), (6.63, b(0.045, 1.0), 0.4 * h)]);
            (0.004, 0.015)
        }
        Kind::Gong => {
            for k in 0..14 {
                let r = [0.5, 0.74, 1.0, 1.02, 1.42, 1.79, 2.03, 2.46, 2.91, 3.37, 4.02, 4.61, 5.35, 6.4][k] * d.between(0.995, 1.005);
                o.push((r, b(0.5 / (1.0 + k as f32 * 0.35), k as f32 * 0.09), (9.0 / (1.0 + k as f32 * 0.28)) * h));
            }
            (0.06, 0.0)
        }
        Kind::Felt => {
            // (strings of steel are a little too stiff: their overtones are too high)
            let stiff = 0.00022 * (hz / 220.0).powf(1.2);
            for k in 1..=((7000.0 / hz) as i32).clamp(2, 12) {
                let n = k as f32;
                let a = n.powf(-1.75) * (0.55 + 0.45 * (n * 0.39).cos().abs()) * hard.powf((n - 1.0) * 0.13);
                o.push((n * (1.0 + stiff * n * n).sqrt(), a, 4.2 * h / (1.0 + 0.42 * (n - 1.0))));
            }
            // three strings to a key, and they never agree
            o.push((1.0007, 0.42, 6.5 * h));
            o.push((2.0021, 0.10, 3.5 * h));
            (0.0032, 0.09)
        }
        Kind::Harp => {
            for k in 1..=((9000.0 / hz) as i32).clamp(3, 14) {
                let n = k as f32;
                // (plucked at a fifth of its length: every fifth overtone is missing)
                let a = n.powf(-1.25) * ((n * std::f32::consts::PI / 5.3).sin().abs() + 0.05) * hard.powf((n - 1.0) * 0.10);
                o.push((n * (1.0 + 0.00009 * n * n), a * 1.4, 2.6 * h / (1.0 + 0.30 * (n - 1.0))));
            }
            (0.0010, 0.05)
        }
        Kind::Tick => {
            o.extend([(1.0, 1.0, 0.07), (2.71, 0.5, 0.045), (4.3, 0.3, 0.03), (6.1, 0.2, 0.02)]);
            (0.0006, 0.25)
        }
        Kind::Skin => {
            o.extend([(1.0, 1.0, 0.42), (1.59, 0.55, 0.26), (2.14, 0.35, 0.18), (2.30, 0.25, 0.16), (2.65, 0.2, 0.12), (2.92, 0.15, 0.10)]);
            (0.0016, 0.22)
        }
    }
}
/// Something that has been struck, and fades.
pub struct Ping {
    c: [f32; MOST],
    s: [f32; MOST],
    kc: [f32; MOST],
    ks: [f32; MOST],
    n: usize,
    left: i32,
    rise: f32,
    rise_k: f32,
    knock: f32,
    knock_k: f32,
    felt: Svf,
    felt_c: Cut,
    dice: Dice,
    tremble: f32,
    phase: f32,
    pub spot: Spot,
    wet: f32,
    /// seconds before it begins
    wait: f32,
    /// it has to make room for another one
    leave: f32,
}
impl Ping {
    pub fn new(kind: Kind, hz: f32, loud: f32, at: Where, seed: u32) -> Ping {
        let mut dice = Dice(seed.wrapping_mul(2_654_435_761) | 1);
        dice.raw();
        let mut l = Parts { l: [(0.0, 0.0, 0.0); MOST], n: 0, hz };
        let hard = loud.clamp(0.03, 1.0).sqrt();
        let (rise, knock) = parts(kind, hz, hard, &mut dice, &mut l);
        let l = &l.l[..l.n];
        let mut p = Ping {
            c: [0.0; MOST],
            s: [0.0; MOST],
            kc: [0.0; MOST],
            ks: [0.0; MOST],
            n: l.len().next_multiple_of(4).min(MOST),
            left: 0,
            rise: 0.0,
            rise_k: pace(rise),
            knock: knock * loud,
            knock_k: 1.0 - pace(0.006),
            felt: Svf::default(),
            felt_c: Cut::new((hz * 3.2).clamp(300.0, 5000.0), 0.8),
            dice,
            tremble: if kind == Kind::Vibes { 0.22 } else { 0.0 },
            phase: 0.0,
            spot: Spot::new(at),
            wet: 1.0,
            wait: 0.0,
            leave: 1.0,
        };
        let sum = l.iter().map(|p| p.1).sum::<f32>().max(1e-3);
        let mut longest = 0.0f32;
        for (i, (r, a, t)) in l.iter().enumerate() {
            let w = hz * r / RATE;
            let g = 10f32.powf(-3.0 / (t * 1.25 * RATE));
            (p.kc[i], p.ks[i]) = (g * sin1(w + 0.25), g * sin1(w));
            // (each begins somewhere else: together they would make a click)
            let ph = if i == 0 { 0.0 } else { p.dice.roll() };
            let a = a / sum.sqrt() * loud;
            (p.c[i], p.s[i]) = (a * sin1(ph + 0.25), a * sin1(ph));
            longest = longest.max(*t);
        }
        p.left = (longest * 1.25 * RATE) as i32;
        p
    }
    pub fn wet(mut self, w: f32) -> Ping {
        self.wet = w;
        self
    }
    pub fn later(mut self, s: f32) -> Ping {
        self.wait = s;
        self
    }
    pub fn leave(&mut self) {
        self.leave = 0.999;
    }
    pub fn leaving(&self) -> bool {
        self.leave < 1.0
    }
    /// How loud it still is, more or less.
    pub fn loud(&self) -> f32 {
        if self.wait > 0.0 { return 1.0 }
        (self.c[0] * self.c[0] + self.s[0] * self.s[0]).sqrt() + (self.c[1] * self.c[1] + self.s[1] * self.s[1]).sqrt()
    }
    /// False: it is gone.
    pub fn play(&mut self, e: &Ear, dry: &mut Pairs, wet: &mut Pairs) -> bool {
        if self.wait > 0.0 {
            self.wait -= STEP;
            return !self.leaving();
        }
        self.spot.aim(e);
        let mut o = [0.0f32; BLOCK];
        // four at a time, which is what the processor likes
        for q in (0..self.n).step_by(4) {
            let mut c: [f32; 4] = std::array::from_fn(|i| self.c[q + i]);
            let mut s: [f32; 4] = std::array::from_fn(|i| self.s[q + i]);
            let kc: [f32; 4] = std::array::from_fn(|i| self.kc[q + i]);
            let ks: [f32; 4] = std::array::from_fn(|i| self.ks[q + i]);
            for v in o.iter_mut() {
                let mut t = [0.0f32; 4];
                for i in 0..4 {
                    let x = c[i] * kc[i] - s[i] * ks[i];
                    let y = c[i] * ks[i] + s[i] * kc[i];
                    c[i] = x;
                    s[i] = y;
                    t[i] = y;
                }
                *v += t[0] + t[1] + t[2] + t[3];
            }
            self.c[q..q + 4].copy_from_slice(&c);
            self.s[q..q + 4].copy_from_slice(&s);
        }
        if self.rise < 0.9999 {
            for v in o.iter_mut() {
                self.rise += (1.0 - self.rise) * self.rise_k;
                *v *= self.rise;
            }
        }
        if self.knock > 1e-5 {
            for v in o.iter_mut() {
                let n = self.dice.noise() * self.knock;
                *v += self.felt.band(&self.felt_c, n);
                self.knock *= self.knock_k;
            }
        }
        if self.tremble > 0.0 {
            let a = sin1(self.phase);
            self.phase += STEP * 4.6;
            let b = sin1(self.phase);
            for (i, v) in o.iter_mut().enumerate() {
                *v *= 1.0 - self.tremble * (0.5 + 0.5 * mix(a, b, i as f32 / BLOCK as f32));
            }
        }
        if self.leaving() {
            for v in o.iter_mut() {
                self.leave -= 0.0025;
                *v *= self.leave.max(0.0);
            }
        }
        self.spot.play(&o, dry, wet, self.wet);
        self.left -= BLOCK as i32;
        self.left > 0 && self.leave > 0.0
    }
}

/// Something that begins high and falls, or the other way round: a drum, a drop.
pub struct Blip {
    phase: f32,
    hz: f32,
    to: f32,
    bend: f32,
    loud: f32,
    fade: f32,
    rise: f32,
    soft: f32,
    pub spot: Spot,
    wet: f32,
}
impl Blip {
    /// A drum so soft that one feels it more than one hears it.
    pub fn kick(hz: f32, loud: f32) -> Blip {
        Blip { phase: 0.0, hz: hz * 2.6, to: hz, bend: pace_block(0.030), loud, fade: (-STEP / 0.16).exp(), rise: 0.0, soft: 0.012, spot: Spot::new(Where::Head(glam::Vec3::new(0.0, -0.2, 0.6))), wet: 0.10 }
    }
    /// Not even a drum: something large draws a breath.
    pub fn sigh(hz: f32, loud: f32) -> Blip {
        Blip { phase: 0.0, hz: hz * 1.12, to: hz, bend: pace_block(0.20), loud, fade: (-STEP / 0.42).exp(), rise: 0.0, soft: 0.0006, spot: Spot::new(Where::Head(glam::Vec3::new(0.0, -0.2, 0.6))), wet: 0.25 }
    }
    /// A bubble of air under a surface.
    pub fn drop(hz: f32, loud: f32, at: Where) -> Blip {
        Blip { phase: 0.0, hz, to: hz * 2.1, bend: pace_block(0.10), loud, fade: (-STEP / 0.030).exp(), rise: 0.0, soft: 0.012, spot: Spot::new(at), wet: 1.4 }
    }
    /// Something small that is glad: from one height to another, and gone.
    pub fn chirp(hz: f32, to: f32, long: f32, loud: f32, at: Where) -> Blip {
        Blip { phase: 0.0, hz, to, bend: pace_block(long * 0.5), loud, fade: (-STEP / (long * 0.45)).exp(), rise: 0.0, soft: 0.006, spot: Spot::new(at), wet: 1.6 }
    }
    pub fn play(&mut self, e: &Ear, dry: &mut Pairs, wet: &mut Pairs) -> bool {
        self.spot.aim(e);
        let was = (self.hz, self.loud);
        self.hz += (self.to - self.hz) * self.bend;
        self.loud *= self.fade;
        let mut o = [0.0f32; BLOCK];
        for (i, v) in o.iter_mut().enumerate() {
            let t = i as f32 / BLOCK as f32;
            self.rise += (1.0 - self.rise) * self.soft;
            self.phase += mix(was.0, self.hz, t) / RATE;
            *v = sin1(self.phase) * mix(was.1, self.loud, t) * self.rise;
        }
        self.phase = self.phase.fract();
        self.spot.play(&o, dry, wet, self.wet);
        self.loud > 1e-4
    }
}

/// A held sound of many. Both ears hear the same wave, each at another moment of it.
pub struct Pad {
    pub tone: Tone,
    pub hz: f32,
    pub loud: f32,
    /// how fast it gets there, in seconds
    pub glide: f32,
    pub swell: f32,
    /// what is above is taken away
    pub open: f32,
    /// -1..1, and how much of it goes into the place
    pub pan: f32,
    pub wet: f32,
    now_hz: f32,
    now_loud: f32,
    pos: [u32; 4],
    f: [[Soft; 2]; 2],
    phase: f32,
}
impl Pad {
    pub fn new(tone: Tone, hz: f32, seed: u32) -> Pad {
        let mut d = Dice(seed.wrapping_mul(2_654_435_761) | 1);
        d.raw();
        Pad { tone, hz, loud: 0.0, glide: 0.05, swell: 1.2, open: 6000.0, pan: 0.0, wet: 0.7, now_hz: hz, now_loud: 0.0, pos: std::array::from_fn(|_| d.raw()), f: Default::default(), phase: d.roll() }
    }
    pub fn at(mut self, pan: f32, wet: f32) -> Pad {
        self.pan = pan;
        self.wet = wet;
        self
    }
    /// Begins at this height, instead of gliding there from the last one.
    pub fn jump(&mut self, hz: f32) {
        self.hz = hz;
        self.now_hz = hz;
    }
    pub fn play(&mut self, w: &Waves, dry: &mut Pairs, wet: &mut Pairs) {
        let (l0, h0) = (self.now_loud, self.now_hz);
        self.now_loud += (self.loud - self.now_loud) * pace_block(self.swell);
        // (in steps of the ear, not of numbers)
        self.now_hz *= (self.hz / self.now_hz).powf(pace_block(self.glide));
        if l0 < 2e-5 && self.now_loud < 2e-5 {
            return;
        }
        self.phase = (self.phase + STEP * 0.17).fract();
        let sway = 1.0 + 0.0011 * sin1(self.phase);
        let (a, b, m) = w.of(self.tone, self.now_hz);
        let (ga, gb) = (sin1((1.0 - m) * 0.25), sin1(m * 0.25));
        let hz = 0.5 * (h0 + self.now_hz);
        let (sa, sb) = ([a.step(hz * sway), a.step(hz * (2.0 - sway))], [b.step(hz * sway), b.step(hz * (2.0 - sway))]);
        let k = Soft::at(self.open);
        let pan = [(1.0 - self.pan).min(1.0), (1.0 + self.pan).min(1.0)];
        let (one, two) = (ga > 0.001, gb > 0.001);
        for i in 0..BLOCK {
            let g = mix(l0, self.now_loud, i as f32 / BLOCK as f32);
            for e in 0..2 {
                let mut v = 0.0;
                if one {
                    v += a.read(self.pos[e]) * ga;
                }
                if two {
                    v += b.read(self.pos[e + 2]) * gb;
                }
                self.pos[e] = self.pos[e].wrapping_add(sa[e]);
                self.pos[e + 2] = self.pos[e + 2].wrapping_add(sb[e]);
                let v = self.f[e][0].low(k, v);
                let v = self.f[e][1].low(k, v) * g * pan[e];
                dry[i][e] += v;
                wet[i][e] += v * self.wet;
            }
        }
    }
}

/// Somebody who sings alone.
pub struct Throat {
    phase: [f32; 3],
    hz: f32,
    pub want: f32,
    loud: f32,
    pub on: f32,
    /// 0 oo .. 1 ah
    pub open: f32,
    now_open: f32,
    held: f32,
    trill: f32,
    f: [[Svf; 3]; 2],
    breath: Pink,
    /// how much of it is a glass that sings along
    pub glass: f32,
    pub spot: [Spot; 2],
    pub wet: f32,
}
fn saw(p: f32, dt: f32) -> f32 {
    // (the edge is rounded where it would be sharper than the samples)
    let mut v = 2.0 * p - 1.0;
    if p < dt {
        let t = p / dt;
        v -= t + t - t * t - 1.0;
    } else if p > 1.0 - dt {
        let t = (p - 1.0) / dt;
        v -= t * t + t + t + 1.0;
    }
    v
}
impl Throat {
    pub fn new(seed: u32) -> Throat {
        Throat { phase: [0.0, 0.33, 0.7], hz: 220.0, want: 220.0, loud: 0.0, on: 0.0, open: 0.4, now_open: 0.4, held: 0.0, trill: 0.0, f: Default::default(), breath: Pink::new(seed), glass: 0.35, spot: [Spot::new(Where::Head(glam::Vec3::Z)), Spot::new(Where::Head(glam::Vec3::Z))], wet: 1.0 }
    }
    pub fn play(&mut self, e: &Ear, dry: &mut Pairs, wet: &mut Pairs) {
        let begins = self.loud < 1e-3 && self.on > 0.0;
        if begins {
            self.hz = self.want * 0.985;
            self.held = 0.0;
        }
        let was = self.loud;
        self.loud += (self.on - self.loud) * pace_block(if self.on > self.loud { 0.07 } else { 0.22 });
        if self.loud < 1e-4 && was < 1e-4 {
            return;
        }
        self.held += STEP;
        self.now_open += (self.open - self.now_open) * pace_block(0.12);
        self.hz *= (self.want / self.hz).powf(pace_block(0.045));
        self.trill = (self.trill + STEP * 5.1).fract();
        let deep = 0.0075 * ease(0.35, 1.6, self.held);
        let o = self.now_open;
        let small = (self.hz / 220.0).powf(0.15);
        let cuts = [Cut::new(mix(330.0, 740.0, o) * small, 5.0), Cut::new(mix(760.0, 1180.0, o) * small, 7.0), Cut::new(mix(2500.0, 2750.0, o) * small, 9.0)];
        let gain = [1.0, mix(0.34, 0.62, o), mix(0.05, 0.16, o)];
        for (v, spot) in self.spot.iter_mut().enumerate() {
            spot.aim(e);
            let vib = 1.0 + deep * sin1(self.trill + v as f32 * 0.31);
            let hz = self.hz * vib * if v == 0 { 0.9982 } else { 1.0018 };
            let dt = hz / RATE;
            let mut b = [0.0f32; BLOCK];
            for (i, b) in b.iter_mut().enumerate() {
                self.phase[v] += dt;
                self.phase[v] -= self.phase[v].floor();
                let x = saw(self.phase[v], dt) * 0.5 + self.breath.next() * 0.10;
                let mut y = 0.0;
                for k in 0..3 {
                    y += self.f[v][k].band(&cuts[k], x) * gain[k];
                }
                let g = mix(was, self.loud, i as f32 / BLOCK as f32);
                *b = (y * 0.55 + sin1(self.phase[v]) * self.glass * 0.5) * g;
            }
            spot.play(&b, dry, wet, self.wet);
        }
    }
}

/// The one who sings under the sea.
pub struct Whale {
    t: f32,
    long: f32,
    hz: f32,
    loud: f32,
    phase: [f32; 3],
    f: [Svf; 2],
    pub spot: Spot,
    dice: Dice,
    rough: f32,
    lift: f32,
    fall: f32,
    wob: f32,
}
impl Whale {
    pub fn new(hz: f32, long: f32, loud: f32, at: Where, seed: u32) -> Whale {
        let mut d = Dice(seed.wrapping_mul(2_654_435_761) | 1);
        d.raw();
        Whale { t: 0.0, long, hz, loud, phase: [0.0, 0.3, 0.6], f: Default::default(), spot: Spot::new(at), rough: d.between(0.1, 0.5), lift: d.between(0.25, 0.55), fall: d.between(0.2, 0.75), wob: d.between(3.6, 5.2), dice: d }
    }
    pub fn play(&mut self, e: &Ear, dry: &mut Pairs, wet: &mut Pairs) -> bool {
        self.spot.aim(e);
        let shape = |u: f32| {
            // up from below, over the note, held, and away
            let up = -self.lift * (1.0 - ease(0.0, 0.26, u)).powi(2);
            let over = 0.07 * (-((u - 0.30) / 0.09).powi(2)).exp();
            let away = -self.fall * ease(0.66, 1.0, u).powi(2);
            let loud = ease(0.0, 0.16, u) * (1.0 - ease(0.60, 1.0, u)).powf(1.3);
            ((up + over + away).exp2(), loud)
        };
        let (a, b) = (shape(self.t / self.long), shape((self.t + STEP) / self.long));
        let u = self.t / self.long;
        let vib = 1.0 + 0.012 * ease(0.3, 0.5, u) * sin1(self.t * self.wob);
        let hz = self.hz * a.0 * vib;
        let hz2 = self.hz * b.0 * vib;
        // its mouth is a cave: what rings in it moves with the note
        let c = [Cut::new((hz * 2.0).clamp(120.0, 1500.0) + 160.0 * ease(0.1, 0.5, u), 1.5), Cut::new((hz * 5.0).clamp(500.0, 2600.0), 2.4)];
        let mut o = [0.0f32; BLOCK];
        for (i, o) in o.iter_mut().enumerate() {
            let t = i as f32 / BLOCK as f32;
            let dt = mix(hz, hz2, t) / RATE;
            for (k, m) in [1.0, 0.5, 2.0].into_iter().enumerate() {
                self.phase[k] += dt * m;
                self.phase[k] -= self.phase[k].floor();
            }
            // it begins with a growl: half the tone, trembling
            let growl = self.rough * (1.0 - ease(0.12, 0.34, u));
            let s = saw(self.phase[0], dt) * (1.0 - growl) + saw(self.phase[1], dt * 0.5) * growl * 1.2;
            let x = s + self.dice.noise() * 0.05;
            let y = self.f[0].band(&c[0], x) * 0.66 + self.f[1].band(&c[1], x) * 0.05 + sin1(self.phase[0]) * 0.46 + sin1(self.phase[2]) * 0.07;
            *o = y * mix(a.1, b.1, t) * self.loud;
        }
        self.spot.play(&o, dry, wet, 1.5);
        self.t += STEP;
        self.t < self.long
    }
}
