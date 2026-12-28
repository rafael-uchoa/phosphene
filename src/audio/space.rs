//! Where a sound is, and what the place makes of it.
use super::dsp::*;
use glam::{Quat, Vec3};

pub type Pairs = [[f32; 2]; BLOCK];

/// Where something is heard.
#[derive(Clone, Copy, Debug)]
pub enum Where {
    /// at a spot of this place
    At(Vec3),
    /// in this direction, wherever one goes
    Sky(Vec3),
    /// as seen from the head (x right, y up, z ahead): it comes along
    Head(Vec3),
}
#[derive(Clone, Copy, Debug)]
pub struct Ear {
    pub at: Vec3,
    pub rot: Quat,
    /// how far one hears here: at this distance everything is half as loud
    pub far: f32,
}
impl Where {
    pub fn seen(&self, e: &Ear) -> Vec3 {
        match *self {
            Where::At(p) => e.rot.inverse() * (p - e.at),
            Where::Sky(d) => e.rot.inverse() * d,
            Where::Head(v) => v,
        }
    }
}
/// One sound on its way to two ears: it reaches one of them a little earlier, and the other one in the shadow of the head.
#[derive(Clone)]
pub struct Spot {
    pub at: Where,
    buf: [f32; 64],
    i: usize,
    late: [f32; 2],
    loud: [f32; 2],
    dull: [Soft; 2],
    open: [f32; 2],
    to_late: [f32; 2],
    to_loud: [f32; 2],
    to_open: [f32; 2],
    pub send: f32,
    fresh: bool,
}
impl Spot {
    pub fn new(at: Where) -> Spot {
        Spot { at, buf: [0.0; 64], i: 0, late: [1.0; 2], loud: [0.0; 2], dull: [Soft::default(); 2], open: [1.0; 2], to_late: [1.0; 2], to_loud: [0.0; 2], to_open: [1.0; 2], send: 0.0, fresh: true }
    }
    pub fn aim(&mut self, e: &Ear) {
        let v = self.at.seen(e);
        let d = v.length();
        let n = if d > 1e-3 { v / d } else { Vec3::Z };
        // (very near everything is in the middle)
        let side = n.x * (d / (d + 0.35));
        let far = 1.0 / (1.0 + (d / e.far).powi(2) * 0.6 + d / e.far * 0.4);
        let behind = (-n.z).max(0.0);
        for (k, s) in [(0, -side), (1, side)] {
            // s: how much this ear faces it
            self.to_late[k] = 1.5 + (1.0 - s) * 0.5 * 30.0;
            self.to_loud[k] = far * (0.5 + 0.5 * s).powf(0.42) * (1.0 - 0.12 * behind);
            self.to_open[k] = Soft::at(mix(1700.0, 17_000.0, (0.5 + 0.5 * s).powf(0.8)) * (1.0 - 0.45 * behind) / (1.0 + d / (e.far * 6.0)));
        }
        // (from far away one hears more of the place than of the thing)
        self.send = (0.35 + 0.65 * d / (d + e.far)) * far.sqrt();
        if self.fresh {
            self.fresh = false;
            (self.late, self.loud, self.open) = (self.to_late, self.to_loud, self.to_open);
        }
    }
    pub fn play(&mut self, x: &[f32; BLOCK], dry: &mut Pairs, wet: &mut Pairs, wetness: f32) {
        let k = 1.0 / BLOCK as f32;
        let mut dl = [0.0f32; 2];
        let mut dg = [0.0f32; 2];
        for e in 0..2 {
            // (the way gets longer or shorter slowly: a jump would be a click)
            dl[e] = (self.to_late[e] - self.late[e]).clamp(-1.0, 1.0) * k;
            // (and so does how loud it is: after a gate the same thing may be at another distance)
            dg[e] = (self.to_loud[e] - self.loud[e]) * k * 0.12;
            self.open[e] = self.to_open[e];
        }
        let send = self.send * wetness;
        for i in 0..BLOCK {
            self.buf[self.i & 63] = x[i];
            for e in 0..2 {
                self.late[e] += dl[e];
                self.loud[e] += dg[e];
                let l = self.late[e];
                let n = l as usize;
                let f = l - n as f32;
                let (a, b) = (self.buf[(self.i + 64 - n) & 63], self.buf[(self.i + 63 - n) & 63]);
                let v = self.dull[e].low(self.open[e], a + (b - a) * f) * self.loud[e];
                dry[i][e] += v;
            }
            // the place hears it from the middle, a little to the side
            let s = x[i] * send;
            wet[i][0] += s * (0.72 + 0.28 * (self.loud[0] - self.loud[1]));
            wet[i][1] += s * (0.72 + 0.28 * (self.loud[1] - self.loud[0]));
            self.i += 1;
        }
    }
}

/// What kind of place it is, for the ears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hall {
    /// how large, 0.3 a room .. 1 a cathedral .. 1.4 a sky
    pub size: f32,
    /// seconds until nothing is left; how much longer for what is low
    pub long: f32,
    pub low: f32,
    /// where the walls begin to swallow, in hertz
    pub dull: f32,
    /// how much of it climbs an octave each time it comes round
    pub climb: f32,
    pub loud: f32,
}
impl Default for Hall {
    fn default() -> Hall {
        Hall { size: 1.0, long: 4.0, low: 1.2, dull: 5000.0, climb: 0.0, loud: 1.0 }
    }
}
const N: usize = 16;
const PRIMES: [usize; N] = [1123, 1327, 1511, 1693, 1879, 2069, 2273, 2467, 2683, 2879, 3083, 3301, 3527, 3739, 3947, 4159];
const ROOM: usize = 8192;

/// Sixteen long ways round, all of them joined: what goes in once comes out as a cloud.
pub struct Echo {
    buf: Vec<[f32; N]>,
    i: usize,
    hall: Hall,
    len: [f32; N],
    keep: [f32; N],
    deep: [f32; N],
    dull: f32,
    lows: [f32; N],
    lp: [f32; N],
    sway: [f32; N],
    /// it is spread a little before it goes in
    smear: [Vec<f32>; 8],
    si: usize,
    /// what climbs: two readers that take turns
    up: Vec<f32>,
    ui: usize,
    uphase: f32,
    ulow: Soft,
    pre: Vec<[f32; 2]>,
    pi: usize,
    /// is there anything left in it
    pub alive: f32,
}
const SMEAR: [usize; 8] = [229, 347, 523, 797, 241, 367, 541, 773];
impl Echo {
    pub fn new(hall: Hall) -> Echo {
        let mut e = Echo {
            buf: vec![[0.0; N]; ROOM],
            i: 0,
            hall,
            len: [0.0; N],
            keep: [0.0; N],
            deep: [0.0; N],
            dull: 0.5,
            lows: [0.0; N],
            lp: [0.0; N],
            sway: std::array::from_fn(|k| k as f32 * 0.137),
            smear: std::array::from_fn(|k| vec![0.0; SMEAR[k]]),
            si: 0,
            up: vec![0.0; 8192],
            ui: 0,
            uphase: 0.0,
            ulow: Soft::default(),
            pre: vec![[0.0; 2]; 2048],
            pi: 0,
            alive: 0.0,
        };
        e.tune(hall);
        e
    }
    pub fn tune(&mut self, h: Hall) {
        self.hall = h;
        for k in 0..N {
            self.len[k] = (PRIMES[k] as f32 * h.size * 1.35).clamp(64.0, ROOM as f32 - 80.0);
            self.keep[k] = 10f32.powf(-3.0 * self.len[k] / (h.long * RATE));
            // (what is low goes round longer)
            self.deep[k] = 10f32.powf(-3.0 * self.len[k] / (h.long * h.low * RATE)) - self.keep[k];
        }
        self.dull = Soft::at(h.dull);
    }
    pub fn play(&mut self, inp: &Pairs, out: &mut Pairs) {
        let mut loudest = 0.0f32;
        let kl = Soft::at(240.0);
        let kd = self.dull;
        // the ways change their length a little, all the time: without that it would ring like a tin
        let mut d: [f32; N] = [0.0; N];
        for k in 0..N {
            self.sway[k] = (self.sway[k] + STEP * (0.11 + 0.037 * k as f32)).fract();
            d[k] = self.len[k] + 9.0 * sin1(self.sway[k]);
        }
        let mut dd: [f32; N] = [0.0; N];
        for k in 0..N {
            let next = self.sway[k] + STEP * (0.11 + 0.037 * k as f32);
            dd[k] = 9.0 * (sin1(next) - sin1(self.sway[k])) / BLOCK as f32;
        }
        for s in 0..BLOCK {
            // ---- in: a moment later, and smeared
            self.pre[self.pi & 2047] = inp[s];
            let q = self.pre[(self.pi + 2048 - 900) & 2047];
            self.pi += 1;
            let mut x = q;
            for c in 0..2 {
                for k in 0..4 {
                    let b = &mut self.smear[c * 4 + k];
                    let n = b.len();
                    let at = self.si % n;
                    let old = b[at];
                    let v = x[c] + old * 0.62;
                    b[at] = v;
                    x[c] = old - v * 0.62;
                }
            }
            self.si += 1;
            // ---- what climbs
            if self.hall.climb > 0.0 {
                self.uphase += 1.0 / 3000.0;
                if self.uphase >= 1.0 {
                    self.uphase -= 1.0;
                }
                let read = |p: f32| {
                    // (runs twice as fast as it is written: an octave up)
                    let back = 3000.0 * (1.0 - p) + 4.0;
                    let n = back as usize;
                    let f = back - n as f32;
                    let a = self.up[(self.ui + 8192 - n) & 8191];
                    let b = self.up[(self.ui + 8191 - n) & 8191];
                    (a + (b - a) * f) * (0.5 - 0.5 * sin1(p + 0.25))
                };
                let p2 = (self.uphase + 0.5).fract();
                let v = read(self.uphase) + read(p2);
                let v = self.ulow.low(0.45, v) * self.hall.climb;
                x[0] += v;
                x[1] += v;
            }
            // ---- round
            let mut y = [0.0f32; N];
            for k in 0..N {
                d[k] += dd[k];
                let n = d[k] as usize;
                let f = d[k] - n as f32;
                let a = self.buf[(self.i + ROOM - n) & (ROOM - 1)][k];
                let b = self.buf[(self.i + ROOM - 1 - n) & (ROOM - 1)][k];
                y[k] = a + (b - a) * f;
            }
            for k in 0..N {
                self.lp[k] += (y[k] - self.lp[k]) * kd;
                self.lows[k] += (self.lp[k] - self.lows[k]) * kl;
                y[k] = self.lp[k] * self.keep[k] + self.lows[k] * self.deep[k];
            }
            let (mut l, mut r) = (0.0, 0.0);
            for k in 0..N / 2 {
                let sg = if k & 1 == 0 { 1.0 } else { -1.0 };
                l += y[k * 2] * sg;
                r += y[k * 2 + 1] * sg;
            }
            out[s][0] += l * 0.34 * self.hall.loud;
            out[s][1] += r * 0.34 * self.hall.loud;
            loudest = loudest.max(l.abs()).max(r.abs());
            if self.hall.climb > 0.0 {
                self.up[self.ui & 8191] = (l + r) * 0.25;
                self.ui += 1;
            }
            // everybody hears everybody (a matrix of ones and minus ones, in four steps)
            for h in [1usize, 2, 4, 8] {
                let mut k = 0;
                while k < N {
                    for j in k..k + h {
                        let (a, b) = (y[j], y[j + h]);
                        y[j] = a + b;
                        y[j + h] = a - b;
                    }
                    k += h * 2;
                }
            }
            let to = &mut self.buf[self.i & (ROOM - 1)];
            for k in 0..N {
                to[k] = y[k] * 0.25 + x[k & 1] * 0.5;
            }
            self.i += 1;
        }
        self.alive = loudest;
    }
}

/// Keeps the loudest moments below the edge, and knows of them a moment before they come.
pub struct Lid {
    buf: Vec<[f32; 2]>,
    i: usize,
    gain: f32,
    hold: f32,
}
const AHEAD: usize = 128;
impl Lid {
    pub fn new() -> Lid {
        Lid { buf: vec![[0.0; 2]; AHEAD], i: 0, gain: 1.0, hold: 1.0 }
    }
    pub fn play(&mut self, x: &mut Pairs) {
        const TOP: f32 = 0.86;
        for s in x.iter_mut() {
            let p = s[0].abs().max(s[1].abs());
            let want = if p > TOP { TOP / p } else { 1.0 };
            // (down within the time it takes to come out, up again slowly)
            self.hold = if want < self.hold { want } else { self.hold + (1.0 - self.hold) * 0.00012 };
            self.gain += (self.hold - self.gain) * if self.hold < self.gain { 0.045 } else { 0.002 };
            let o = self.buf[self.i % AHEAD];
            self.buf[self.i % AHEAD] = *s;
            self.i += 1;
            for c in 0..2 {
                // the last bit is rounded off softly
                let v = o[c] * self.gain;
                s[c] = if v.abs() > 0.80 { v.signum() * (0.80 + 0.18 * (1.0 - (-(v.abs() - 0.80) / 0.18).exp())) } else { v };
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn echoes_fade() {
        let mut e = Echo::new(Hall { long: 2.0, climb: 0.3, ..Default::default() });
        let mut i = [[0.0; 2]; BLOCK];
        i[0] = [1.0, 1.0];
        let (mut early, mut late) = (0.0f32, 0.0f32);
        for b in 0..(RATE as usize * 5 / BLOCK) {
            let mut o = [[0.0; 2]; BLOCK];
            e.play(&i, &mut o);
            i = [[0.0; 2]; BLOCK];
            let p = o.iter().map(|v| v[0] * v[0] + v[1] * v[1]).sum::<f32>();
            assert!(p.is_finite());
            if b < 400 { early += p } else if b > 3000 { late += p }
        }
        assert!(early > 1e-3 && late < early * 1e-4, "{early} {late}");
    }
}
