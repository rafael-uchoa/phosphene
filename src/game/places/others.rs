//! Far away, in every direction: the lines of others. Everybody has one, and they all hang together. Whoever flies there finds that
//! each of them is two, like one's own, and that all of them know the same song.
use super::*;
use std::f32::consts::TAU;

/// The near ones one can see well, and the ones behind them.
const NEAR: usize = 56;
const MANY: usize = 236;
/// Points of a near one when somebody visits it; from far away every sixth is enough.
const FINE: usize = 1056;
const COARSE: usize = 6;
/// So near one sees more than a line.
const CLOSE: f32 = 190.0;
/// Points of a thread from one to another.
const M: usize = 30;
/// Metres per second: light, here.
const SPEED: f32 = 95.0;

struct One {
    mid: Vec3,
    /// how far from the middle of all of this
    far: f32,
    first: usize,
    n: usize,
    size: f32,
    /// some were here before oneself, some begin later
    born: f32,
    long: f32,
    spin: f32,
    bright: f32,
    rung: bool,
    /// light that has just come to it, how long ago that was, and how long it still rests
    glow: f32,
    since: f32,
    rest: f32,
}
/// What two of them hang together by. The first ones hang on oneself.
struct Thread {
    a: usize,
    b: Option<usize>,
    long: f32,
    /// light on its way: how far it has come, how strong it is, from `b` to `a` instead
    runs: [(f32, f32, bool); 2],
    /// one is right beside it
    by: bool,
}
impl Thread {
    /// How bright it is at one spot, `u` from one end (the one at `b`) to the other, `far` from the middle.
    fn much(&self, u: f32, far: f32, wave: f32) -> f32 {
        let run: f32 = self.runs.iter().filter(|r| r.1 > 0.0).map(|(at, power, back)| {
            let x = (if *back { u } else { 1.0 - u }) * self.long - at;
            power * if x > 0.0 { (-x * x / 60.0).exp() } else { (x / 26.0).exp() }
        }).sum();
        (0.22 * reached(wave, far) + 1.1 * lit(wave, far)) * (1.0 - far / 1300.0) + 1.5 * run
    }
}
impl One {
    /// How bright it is, and how much of it there is already.
    fn shines(&self, t: f32, wave: f32) -> (f32, f32) {
        let w = self.bright * (0.45 + 0.25 * reached(wave, self.far) + 1.5 * lit(wave, self.far) + 1.2 * self.glow);
        (ease_in(4.0, 24.0, t) * w, ((t - self.born) / self.long).clamp(0.0, 1.0))
    }
    /// Where something that belongs to it is right now.
    fn at(&self, t: f32) -> impl Fn(Vec3) -> Vec3 + use<> {
        let ((s, c), mid) = ((t * self.spin).sin_cos(), self.mid);
        move |p| mid + Vec3::new(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
    }
}
#[derive(Default)]
pub struct Others {
    all: Vec<One>,
    pts: Vec<Vec3>,
    /// the near ones once more, finer: itself, the one that goes with it, and a hair around both
    near: Vec<[Vec3; 3]>,
    /// threads from one to another: place, and how far out
    web: Vec<Vec4>,
    threads: Vec<Thread>,
    /// how all of it looks from far away: first the knots, then the web, each with a point nobody sees before and after it
    kept: Vec<Vec4>,
    knots: usize,
    turn: usize,
    /// what is still to be sung: when, which step, by whom
    song: Vec<(f32, i32, usize)>,
    eye: Vec3,
    /// light that has come back to oneself
    pub home: f32,
}
impl Others {
    /// `me`: one's own line. The nearest of the others hang on it. No thread comes close to `seat`, from where one looks at it.
    pub fn new(me: &[Vec3], seat: Vec3) -> Others {
        let mut d = Dice(90210);
        let mut o = Others { eye: seat, ..Default::default() };
        for k in 0..MANY {
            // evenly in all directions, and then shaken
            let near = k < NEAR;
            let (i, all) = if near { (k, NEAR) } else { (k - NEAR, MANY - NEAR) };
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / all as f32;
            let (s, c) = (i as f32 * 2.399_963 + near as u32 as f32).sin_cos();
            let r = (1.0 - y * y).sqrt();
            let dir = (Vec3::new(r * c, y, r * s) + d.ball() * if near { 0.22 } else { 0.12 }).normalize();
            let far = if near { d.between(165.0, 330.0) } else { mix(360.0, 900.0, d.roll()) };
            let size = d.between(11.0, 19.0);
            // each is a knot, and each is a different one
            let (p, q) = [(2.0, 3.0), (3.0, 2.0), (2.0, 5.0), (3.0, 4.0), (3.0, 5.0), (4.0, 3.0), (2.0, 7.0), (5.0, 3.0)][(d.roll() * if near { 8.0 } else { 4.0 }) as usize % 8];
            let (thick, a, b) = (d.between(0.32, 0.60), d.roll() * TAU, d.between(0.6, 1.4));
            let turn = Quat::from_axis_angle(d.ball().normalize_or(Vec3::Y), d.roll() * TAU);
            let waves: [(Vec3, Vec3, f32); 4] = std::array::from_fn(|h| {
                let h = h as f32 * 2.0 + 1.0;
                (d.ball() * 0.34 / h.sqrt(), d.ball() * 0.34 / h.sqrt(), h)
            });
            let at = |u: f32| {
                let u = u * TAU;
                let ((s, c), (t, e)) = ((u * p).sin_cos(), (u * q + a).sin_cos());
                let v = Vec3::new((1.0 + thick * e) * c, (1.0 + thick * e) * s, thick * t * b);
                let w = waves.iter().map(|(a, b, h)| *a * (u * h).sin() + *b * (u * h).cos()).sum::<Vec3>();
                turn * (v + w) * size * 0.7
            };
            let first = o.pts.len();
            let n = if near { FINE / COARSE } else { 72 };
            if near {
                let l: Vec<Vec3> = (0..FINE).map(|i| at(i as f32 / (FINE - 1) as f32)).collect();
                let mut x = Vec3::X;
                o.near.extend((0..FINE).map(|i| {
                    let t = (l[(i + 1) % FINE] - l[(i + FINE - 1) % FINE]).normalize_or(Vec3::Z);
                    x = (x - t * x.dot(t)).normalize_or(Vec3::X);
                    let (y, u) = (t.cross(x), i as f32 / (FINE - 1) as f32 * TAU);
                    // (it winds around it, sometimes closely and sometimes not)
                    let ((s, c), (s2, c2)) = ((u * 29.0).sin_cos(), (u * -46.0).sin_cos());
                    let wide = 1.05 + 0.45 * (u * 7.0 + a).sin();
                    [l[i], l[i] + (x * c + y * s) * wide, l[i] + (x * c2 + y * s2) * 0.62]
                }));
                o.pts.extend((0..n).map(|i| l[(i as f32 / (n - 1) as f32 * (FINE - 1) as f32) as usize]));
            } else {
                o.pts.extend((0..n).map(|i| at(i as f32 / (n - 1) as f32)));
            }
            o.all.push(One { mid: dir * far, far, first, n, size, born: d.between(-30.0, 36.0), long: d.between(18.0, 34.0), spin: d.between(-0.06, 0.06), bright: d.between(0.55, 1.0) * (280.0 / far).powf(0.45), rung: false, glow: 0.0, since: 99.0, rest: 0.0 });
        }
        // ---- each hangs together with the two nearest that are nearer to the middle, and the first ones with oneself
        for k in 0..MANY {
            let (mid, far) = (o.all[k].mid, o.all[k].far);
            let mut to: Vec<(f32, Vec3, Option<usize>)> = o.all.iter().enumerate().filter(|(_, b)| b.far < far - 12.0).map(|(i, b)| (b.mid.distance(mid), b.mid, Some(i))).collect();
            to.sort_by(|a, b| a.0.total_cmp(&b.0));
            to.truncate(2);
            if k < NEAR && k % 3 == 0 {
                let on = me.iter().step_by(40).copied().min_by(|a, b| a.distance_squared(mid).total_cmp(&b.distance_squared(mid)));
                to.push((far, on.unwrap_or_default(), None));
            }
            for (long, to, b) in to {
                if long > 420.0 {
                    continue;
                }
                let (bend, wave, a) = (d.ball() * 0.17 * long, d.ball() * 0.045 * long, d.roll() * TAU);
                let first = o.web.len();
                for i in 0..M {
                    let u = i as f32 / (M - 1) as f32;
                    let p = to.lerp(mid, u) + (bend + wave * (u * 11.0 + a).sin()) * (u * (1.0 - u) * 4.0);
                    o.web.push(p.extend(p.length()));
                }
                if o.web[first..].iter().any(|p| p.truncate().distance(seat) < 36.0) {
                    o.web.truncate(first);
                } else {
                    o.threads.push(Thread { a: k, b, long, runs: [(0.0, 0.0, false); 2], by: false });
                }
            }
        }
        o.knots = o.pts.len() + 2 * MANY;
        o.kept = vec![Vec4::ZERO; o.knots + o.threads.len() * (M + 2)];
        o
    }
    /// Those the light has reached by now answer, from where they are.
    pub fn answer(&mut self, wave: f32, me: Vec3, cues: &mut Vec<Cue>) {
        for (k, o) in self.all.iter_mut().enumerate().take(NEAR).filter(|(_, o)| o.far < wave && !o.rung) {
            o.rung = true;
            if k % 2 == 0 {
                cues.push(note(k, o.mid, me, 0.26));
            }
        }
    }
    /// Somebody is there, or sings: it is glad, and lets the others know.
    fn touch(&mut self, k: usize, power: f32, from: Option<usize>) {
        let o = &mut self.all[k];
        (o.glow, o.since, o.rest) = (o.glow.max(power), 0.0, 11.0);
        if power < 0.12 {
            return;
        }
        for (i, h) in self.threads.iter_mut().enumerate() {
            if from != Some(i) && (h.a == k || h.b == Some(k)) && let Some(r) = h.runs.iter_mut().find(|r| r.1 <= 0.0) {
                *r = (0.0, power * 0.78, h.a != k);
            }
        }
    }
    /// What one sees of them from far away changes slowly: with every picture a quarter of it is worked out again.
    fn renew(&mut self, t: f32, wave: f32) {
        let Others { all, pts, web, threads, kept, knots, turn, eye, .. } = self;
        *turn = (*turn + 1) % 4;
        for (j, o) in all.iter().enumerate().skip(*turn).step_by(4) {
            let (l, to) = (&pts[o.first..][..o.n], &mut kept[o.first + 2 * j..][..o.n + 2]);
            let ((w, grown), at) = (o.shines(t, wave), o.at(t));
            let tip = grown * (o.n - 1) as f32;
            let k = (tip as usize).min(o.n - 2);
            let end = at(l[k].lerp(l[k + 1], tip - k as f32));
            to[0] = at(l[0]).extend(0.0);
            to[1..].iter_mut().zip(&l[..=k]).for_each(|(to, p)| *to = at(*p).extend(w));
            to[k + 2..].fill(end.extend(0.0));
            to[k + 2].w = w;
        }
        for (i, h) in threads.iter_mut().enumerate().skip(*turn).step_by(4) {
            let (l, to) = (&web[i * M..][..M], &mut kept[*knots + i * (M + 2)..][..M + 2]);
            h.by = l.iter().any(|p| p.truncate().distance_squared(*eye) < 70.0 * 70.0);
            to[0] = l[0].truncate().extend(0.0);
            to[1..].iter_mut().zip(l).enumerate().for_each(|(i, (to, p))| *to = p.truncate().extend(h.much(i as f32 / (M - 1) as f32, p.w, wave)));
            to[M + 1] = l[M - 1].truncate().extend(0.0);
        }
    }
    pub fn tick(&mut self, dt: f32, t: f32, wave: f32, me: Vec3, sung: Option<i32>, cues: &mut Vec<Cue>) {
        self.eye = me;
        self.home = near(self.home, 0.0, 0.7, dt);
        if t < 3.5 || self.all.is_empty() {
            return;
        }
        self.renew(t, wave);
        if t < 4.0 {
            return;
        }
        for o in &mut self.all {
            o.glow = near(o.glow, 0.0, 0.5, dt);
            o.since += dt;
            o.rest -= dt;
        }
        for k in 0..NEAR.min(self.all.len()) {
            let o = &self.all[k];
            let far = o.mid.distance(me) - o.size * 1.2;
            if o.rest <= 0.0 && t > o.born + 4.0 && (far < 12.0 || sung.is_some() && far < 80.0) {
                self.touch(k, 1.0, None);
                // (all of them know it)
                self.song.extend(MOTIF.iter().enumerate().map(|(i, s)| (t + 0.12 + 0.36 * i as f32, s + 5 * (k as i32 % 2), k)));
            }
        }
        self.song.retain(|(when, step, k)| {
            if *when <= t {
                let v = self.all[*k].mid - me;
                cues.push(Cue::Note { step: *step, loud: 0.75, at: me + v.clamp_length_max(11.0), voice: [Voice::Glass, Voice::Bell, Voice::Pluck][k % 3] });
            }
            *when > t
        });
        // ---- what is on its way
        for i in 0..self.threads.len() {
            for r in 0..2 {
                let h = &mut self.threads[i];
                if h.runs[r].1 <= 0.0 {
                    continue;
                }
                h.runs[r].0 += dt * SPEED;
                let (at, power, back) = h.runs[r];
                if at < h.long {
                    continue;
                }
                h.runs[r].1 = 0.0;
                match if back { Some(h.a) } else { h.b } {
                    None => {
                        self.home = self.home.max(power);
                        cues.push(Cue::Note { step: 0, loud: 0.5 * power, at: me + (-me).clamp_length_max(12.0), voice: Voice::Low });
                    }
                    Some(k) if self.all[k].rest <= 0.0 => {
                        cues.push(note(k, self.all[k].mid, me, 0.5 * power));
                        self.touch(k, power, Some(i));
                    }
                    _ => {}
                }
            }
        }
    }
    /// `wave`: how far the light has come that goes out from here.
    pub fn bands(&self, t: f32, wave: f32, way: &mut Vec<Vec4>, bands: &mut Vec<Band>) {
        if t <= 4.0 || self.all.is_empty() {
            return;
        }
        let (first, n) = (way.len(), self.knots as u32);
        way.extend_from_slice(&self.kept[..self.knots]);
        bands.push(Band { first: first as u32, n, width: 0.55, bright: 1.25, hue: HUE, turn: TURN, ..Default::default() });
        bands.push(Band { first: first as u32, n, width: 2.8, bright: 0.11, hue: HUE, turn: TURN, ..Default::default() });
        for (j, o) in self.all.iter().enumerate().take(NEAR).filter(|(_, o)| o.mid.distance(self.eye) < CLOSE) {
            // (its place in the list stays, or all the others would change their colours)
            let at = o.first + 2 * j;
            way[first + at..][..o.n + 2].fill(o.mid.extend(0.0));
            self.visited(j, t, wave, HUE + TURN * at as f32, way, bands);
        }
        // ---- the web shows where the light has been
        if wave > 20.0 || self.threads.iter().any(|h| h.runs[0].1 + h.runs[1].1 > 0.0) {
            let whole = way.len();
            way.extend_from_slice(&self.kept[self.knots..]);
            bands.push(Band { first: whole as u32, n: (way.len() - whole) as u32, width: 0.40, bright: 0.85, hue: 0.60, turn: TURN, ..Default::default() });
            // (whoever flies past one must not see any corners in it)
            const SUB: usize = 8;
            for (i, h) in self.threads.iter().enumerate().filter(|(_, h)| h.by) {
                let (l, at) = (&self.web[i * M..][..M], i * (M + 2));
                way[whole + at..][..M + 2].fill(l[0].truncate().extend(0.0));
                let (first, hue) = (way.len() as u32, 0.60 + TURN * at as f32);
                let n = (M - 1) * SUB;
                way.extend((0..=n).map(|i| {
                    let (k, f) = ((i / SUB).min(M - 2), i as f32 / SUB as f32);
                    let f = f - k as f32;
                    let [a, b, c, d] = [k.saturating_sub(1), k, k + 1, (k + 2).min(M - 1)].map(|j| l[j]);
                    let p = b + ((c - a) * 0.5 + ((a - b * 2.5 + c * 2.0 - d * 0.5) + ((b - c) * 1.5 + (d - a) * 0.5) * f) * f) * f;
                    p.truncate().extend(h.much(i as f32 / n as f32, p.w, wave))
                }));
                bands.push(Band { first, n: n as u32 + 1, width: 0.40, bright: 0.85, hue, turn: TURN / SUB as f32, ..Default::default() });
            }
        }
    }
    /// One of them from nearby: it is two, and light runs through it when it is glad.
    fn visited(&self, j: usize, t: f32, wave: f32, hue: f32, way: &mut Vec<Vec4>, bands: &mut Vec<Band>) {
        let (o, l) = (&self.all[j], &self.near[j * FINE..][..FINE]);
        let ((w, grown), at) = (o.shines(t, wave), o.at(t));
        let d = o.mid.distance(self.eye);
        let step = if d > 110.0 { 3 } else if d > 60.0 { 2 } else { 1 };
        let last = ((grown * (FINE - 1) as f32) as usize).max(step);
        let (near_, by) = (ease_in(CLOSE, 90.0, d), ease_in(130.0, 60.0, d));
        let turn = TURN / COARSE as f32 * step as f32;
        for (k, (wide, bright, hue, turn)) in [(mix(0.55, 0.26, near_), 1.25 + 0.25 * near_, hue, turn), (0.30, 0.95 * near_, 0.16, 0.0), (0.05, 0.75 * by, hue + 0.30, turn)].into_iter().enumerate() {
            if bright < 0.01 {
                continue;
            }
            let first = way.len() as u32;
            way.extend((0..=last).step_by(step).map(|i| at(l[i][k]).extend(w * if grown < 1.0 { ((last - i) as f32 / 60.0).min(1.0) } else { 1.0 })));
            let n = way.len() as u32 - first;
            // (how far its points are from each other)
            let apart = l[FINE / 2][k].distance(l[FINE / 2 + step][k]);
            let b = Band { first, n, width: wide, bright, hue, turn, ..Default::default() };
            bands.push(if k < 2 && near_ > 0.0 { b.rounded(apart) } else { b });
            if k == 0 {
                bands.push(Band { width: mix(2.8, 1.3, near_), bright: 0.11, ..b }.rounded(apart));
            }
        }
        // ---- the light in it, once around and gone
        let u = o.since / 5.5;
        if u < 1.0 && grown >= 1.0 {
            for (k, hue) in [(0, 0.16), (1, 0.08)] {
                let first = way.len() as u32;
                way.extend((0..160).map(|i| {
                    let x = ((u + k as f32 * 0.5 - 0.13 * (1.0 - i as f32 / 159.0)).rem_euclid(1.0) * (FINE - 1) as f32).min(FINE as f32 - 1.01);
                    let (a, f) = (x as usize, x.fract());
                    at(l[a][k].lerp(l[a + 1][k], f)).extend(i as f32 / 159.0)
                }));
                bands.push(Band { first, n: 160, width: 0.45, bright: 5.0 * (1.0 - u) * (u * 12.0).min(1.0), hue, ..Default::default() }.rounded(way[first as usize + 80].truncate().distance(way[first as usize + 81].truncate())));
            }
        }
    }
    /// The point of each that is still on its way, and what shines around them.
    pub fn motes(&self, t: f32, wave: f32, out: &mut Vec<Mote>) {
        let on = ease_in(4.0, 24.0, t);
        if on <= 0.0 {
            return;
        }
        for (k, o) in self.all.iter().enumerate() {
            let l = &self.pts[o.first..o.first + o.n];
            let u = (t - o.born) / o.long;
            if k < NEAR && (0.0..1.0).contains(&u) {
                let at = o.at(t);
                let x = u * (o.n - 1) as f32;
                let k = (x as usize).min(o.n - 2);
                let up = (u * 20.0).min(1.0) * ((1.0 - u) * 20.0).min(1.0);
                out.push(Mote { at: at(l[k].lerp(l[k + 1], x - k as f32)), size: 0.010 * o.far, col: Vec3::new(1.0, 0.92, 0.80) * 1.4 * on * up, kind: 1.0, ..Default::default() });
            }
            let hue = HUE + TURN * (o.first + 2 * k + o.n / 2) as f32;
            let b = on * u.clamp(0.0, 1.0) * o.bright * (0.030 + 0.030 * reached(wave, o.far) + 0.16 * lit(wave, o.far) + 0.13 * o.glow);
            out.push(Mote { at: o.mid, size: 2.6 * o.size, col: lch(0.72, 0.15, hue) * b, ..Default::default() });
        }
    }
}
const HUE: f32 = 0.52;
const TURN: f32 = 0.0011;
/// What one of them says, from where it is.
fn note(k: usize, from: Vec3, me: Vec3, loud: f32) -> Cue {
    let step = [0, 2, 4, 7, 9][k / 2 % 5] + 5 * (k as i32 / 2 % 2) + 5;
    Cue::Note { step, loud, at: me + (from - me).normalize_or(Vec3::Y) * 13.0, voice: Voice::Bell }
}
/// How much one of them shines while the light comes by, and whether it has been there.
fn lit(wave: f32, far: f32) -> f32 {
    let x = (wave - far) / 60.0;
    if x < 0.0 { (-x * x * 8.0).exp() } else { (-x * 0.8).exp() }
}
fn reached(wave: f32, far: f32) -> f32 {
    ((wave - far) / 60.0 + 0.5).clamp(0.0, 1.0)
}
