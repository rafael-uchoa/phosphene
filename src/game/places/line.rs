//! The worldline: everything one has done, all at once, from outside.
//!
//! Two threads wind around a knot: oneself, and the one who went ahead. The turn between them is an odd number of halves, so that where
//! the knot closes the end of the one is the beginning of the other: there has only ever been one.
use super::others::Others;
use super::*;
use std::f32::consts::{PI, TAU};

/// Points along the knot, and how much of it is the way through the places. The rest is what closes it.
const N: usize = 4000;
/// So many of them are one step: all lengths below are in steps, a fifteen-hundredth of the whole.
const FINE: f32 = N as f32 / 1500.0;
const WAY: f32 = 0.885;
/// So many seconds the light needs for one of the two threads.
const LAP: f32 = 10.0;
/// How far from the middle one ends up.
const FAR: f32 = 47.0;
/// How the fine threads wind in each place: how far out, how far around in a step. A tunnel, tendrils, a wide slow swell, tight as a street, loops,
/// a funnel, long arcs, a choir. The last one is the way back
const WIND: [(f32, f32); 9] = [(1.7, 0.42), (0.6, 0.10), (1.3, 0.055), (0.32, 0.26), (0.9, 0.17), (1.5, 0.60), (0.75, 0.035), (1.2, 0.30), (0.5, 0.06)];
const HUES: [f32; 8] = [0.80, 0.36, 0.52, 0.86, 0.06, 0.12, 0.20, 0.95];

struct Pearl {
    at: Vec3,
    u: f32,
    page: u32,
    place: usize,
    r: f32,
    rung: bool,
}
#[derive(Default)]
struct Knot {
    me: Vec<Vec3>,
    guide: Vec<Vec3>,
    /// the fine threads around both of them: how far each point is from what it winds around, and a quarter of a turn later
    fine: Vec<Vec<(Vec3, Vec3)>>,
    /// how far their points are from each other
    apart: f32,
    /// how thick each is where something was sung
    beads: Vec<f32>,
    pearls: Vec<Pearl>,
    /// where each place ends, 0..WAY
    ends: Vec<f32>,
    others: Others,
}
pub struct Line {
    t: f32,
    k: Knot,
    /// somebody else ties it meanwhile: it takes longer than a picture may
    tied: Option<std::thread::JoinHandle<Knot>>,
    head: f32,
    run: f32,
    open: f32,
    dir: Vec3,
    calm: f32,
    /// how far it is to the beginning
    far: f32,
    /// 0..1: one is on the way to the others
    out: f32,
}
/// A knot on a ring: where it is, which way it goes, and which way is out.
fn knot(u: f32) -> (Vec3, Vec3, Vec3) {
    let f = |u: f32| {
        let (s, c) = (TAU * 2.0 * u).sin_cos();
        let (b, a) = (TAU * 3.0 * u).sin_cos();
        let r = 17.0 + 8.5 * a;
        (Vec3::new(r * c, r * s, 8.5 * b), Vec3::new(a * c, a * s, b))
    };
    let (p, n) = f(u);
    let t = (f(u + 1e-3).0 - f(u - 1e-3).0).normalize();
    (p, t, n)
}
/// The way through a place nobody has been to, for whoever comes in through the back door.
fn dream(place: usize, v: f32) -> Vec3 {
    let a = v * TAU;
    match place {
        0 => Vec3::new((a * 1.5).sin() * 0.5, (a * 2.1).cos() * 0.4, v * 8.0),
        1 => Vec3::new((a * 2.0).sin() * 3.0, (a * 5.0).sin() * 0.25, v * 9.0 + (a * 3.0).sin()),
        2 => Vec3::new((a * 1.3).sin() * 4.0, -4.0 * (a * 0.5).sin(), v * 8.0),
        3 => Vec3::new(((v * 7.0).floor() + ease((v * 7.0).fract() * 3.0)) % 2.0 * 2.0, 0.0, v * 9.0),
        4 => Vec3::new((a * 3.0).sin() * 1.5, (a * 3.0).cos() * 0.4, v * 6.0 + (a * 6.0).sin() * 0.8),
        5 => Vec3::new((a * 6.0).sin(), (a * 6.0).cos(), 0.0) * (0.3 + 2.0 * v) + Vec3::Z * v * 7.0,
        6 => Vec3::new(0.3 * (a * 2.0).sin(), (a * 5.0).sin().abs() * 1.4, v * 11.0),
        _ => Vec3::new((a * 2.0).sin() * 3.0, (a * 3.0).sin() * 3.0, v * 5.0),
    }
}
/// `n` points at even distances along a chain.
fn even(p: &[Vec3], n: usize) -> Vec<Vec3> {
    let mut l = vec![0.0f32];
    for w in p.windows(2) {
        l.push(l[l.len() - 1] + w[0].distance(w[1]).max(1e-4));
    }
    let all = l[l.len() - 1];
    let mut k = 0;
    (0..n)
        .map(|i| {
            let s = all * i as f32 / (n - 1) as f32;
            while k + 2 < l.len() && l[k + 1] < s {
                k += 1;
            }
            p[k].lerp(p[k + 1], ((s - l[k]) / (l[k + 1] - l[k])).clamp(0.0, 1.0))
        })
        .collect()
}
/// Rounds every corner, over about seven points to both sides. The ends stay where they are.
fn smooth(p: &mut [Vec3]) {
    let mut q = p.to_vec();
    for wide in [4, 2, 1, 4, 2, 1, 4, 2, 1, 4, 2, 1] {
        q.copy_from_slice(p);
        for i in 1..p.len() - 1 {
            let w = wide.min(i).min(p.len() - 1 - i);
            p[i] = q[i] * 0.5 + (q[i - w] + q[i + w]) * 0.25;
        }
    }
}
impl Line {
    /// From there one sees it best.
    fn side() -> Vec3 {
        let a = 50f32.to_radians();
        Vec3::new(a.cos(), 0.22, a.sin()).normalize()
    }
    pub fn new() -> Line {
        Line { t: 0.0, k: Knot::default(), tied: None, head: 0.0, run: 0.0, open: 0.0, dir: Line::side(), calm: 1.0, far: 99.0, out: 0.0 }
    }
    /// Once all of it is there, light goes out from it in all directions: so far it has come.
    fn wave(&self) -> f32 {
        (self.run * LAP - 0.6).max(0.0) * 95.0
    }
    /// The very first point: where one woke up.
    fn begin() -> Vec3 {
        knot(0.0).0 + knot(0.0).2 * 0.9
    }
}
impl Knot {
    fn tie(trace: &Trace) -> Knot {
        let mut k = Knot::default();
        k.weave(trace);
        k.others = Others::new(&k.me, Line::side() * FAR);
        k
    }
    fn weave(&mut self, trace: &Trace) {
        // ---- how much of the knot each place gets: as much as there was to see, but none too little
        let mut parts: Vec<(Vec<Vec3>, Vec<Vec3>, Vec<(usize, i32)>, f32)> = vec![];
        for k in 0..8 {
            let s: Vec<_> = trace.way.iter().filter(|w| w.place as usize == k).collect();
            if s.len() < 24 {
                let me: Vec<Vec3> = (0..160).map(|i| dream(k, i as f32 / 159.0)).collect();
                let guide = (0..160).map(|i| dream(k, (i as f32 / 159.0 + 0.05).min(1.05)) + Vec3::new((i as f32 * 0.13).sin(), (i as f32 * 0.09).cos(), 0.0) * 0.6).collect();
                parts.push((me, guide, vec![], 9.0));
            } else {
                let me: Vec<Vec3> = s.iter().map(|w| w.me).collect();
                let long: f32 = me.windows(2).map(|w| w[0].distance(w[1])).sum();
                let sung = s.iter().enumerate().filter(|(_, w)| w.sung > -99).map(|(i, w)| (i, w.sung)).collect();
                parts.push((me, s.iter().map(|w| w.guide).collect(), sung, long.clamp(6.0, 60.0).sqrt() * 3.0));
            }
        }
        let all: f32 = parts.iter().map(|p| p.3).sum();
        let way = (N as f32 * WAY) as usize;
        (self.me, self.guide, self.beads) = (vec![], vec![], vec![1.0; N]);
        let mut wander: Vec<(Vec3, Vec3)> = vec![];
        for (k, (me, guide, sung, w)) in parts.iter().enumerate() {
            let n = if k == 7 { way - wander.len() } else { (way as f32 * w / all) as usize };
            let first = wander.len();
            let (a, b) = (even(me, n), even(guide, n));
            // what is left of a way when one takes away where it leads: its turns and its hesitations
            let (s, e) = (a[0], a[n - 1]);
            let lies = |i: usize| s.lerp(e, i as f32 / (n - 1) as f32);
            let big = (0..n).map(|i| (a[i] - lies(i)).length()).fold(0.0, f32::max).max(0.6);
            for i in 0..n {
                let quiet = ease((i.min(n - 1 - i)) as f32 / (n as f32 * 0.12));
                wander.push(((a[i] - lies(i)) / big * 2.1 * quiet, (b[i] - a[i]).clamp_length_max(2.0) * 0.45 * quiet));
            }
            for (i, _) in sung {
                let at = first + (i * n / me.len().max(1)).min(n - 1);
                let long = (4.0 * FINE) as usize;
                for j in at.saturating_sub(long)..(at + long).min(N) {
                    let x = (j as f32 - at as f32) / long as f32;
                    self.beads[j] += 1.6 * (1.0 - x * x).powi(2);
                }
            }
            self.ends.push(wander.len() as f32 / N as f32);
        }
        // ---- wound around the knot
        for i in 0..N {
            let u = i as f32 / (N - 1) as f32;
            let (p, t, n) = knot(u);
            let b = t.cross(n);
            let (s, c) = (TAU * 9.5 * u).sin_cos();
            let (w, g) = wander.get(i).copied().unwrap_or_default();
            let turn = Quat::from_rotation_arc(Vec3::Z, t);
            let off = (n * c + b * s) * 0.9;
            self.me.push(p + off + turn * w);
            self.guide.push(p - off + turn * (w + g));
        }
        smooth(&mut self.me);
        smooth(&mut self.guide);
        self.apart = self.me.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() / (N - 1) as f32;
        // ---- fine threads around both of them
        self.fine = (0..6)
            .map(|k| {
                let (pts, a0, sign) = if k < 4 { (&self.me, k as f32 * PI * 0.5, 1.0) } else { (&self.guide, k as f32 * PI, -1.0) };
                let mut x = Vec3::Y;
                let (mut a, mut aim, mut wide, mut quick, mut place) = (a0, WIND[0].0, WIND[0].0, WIND[0].1, 0);
                (0..N)
                    .map(|i| {
                        while place < 8 && i as f32 / N as f32 > self.ends[place] {
                            place += 1;
                        }
                        let t = (pts[(i + 1).min(N - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Z);
                        x = (x - t * x.dot(t)).normalize_or(Vec3::X);
                        // (from one way of winding slowly into the next)
                        quick += (WIND[place].1 - quick) * 0.04 / FINE;
                        a += quick * sign / FINE;
                        // (how far out follows something that follows: otherwise it would have a corner where a new place begins)
                        aim += (WIND[place].0 - aim) * 0.10 / FINE;
                        wide += (aim * (1.0 + 0.3 * (i as f32 / FINE * 0.021 + a0).sin()) - wide) * 0.10 / FINE;
                        let (s, c) = a.sin_cos();
                        let y = t.cross(x);
                        ((x * c + y * s) * wide, (y * c - x * s) * wide)
                    })
                    .collect()
            })
            .collect();
        // ---- photographs hang where they were taken
        let mut last = 0.0;
        let mut pages: Vec<(f32, u32)> = trace.photos.iter().map(|(i, page)| {
            let k = *page as usize / 2;
            let s: Vec<usize> = (0..trace.way.len()).filter(|j| trace.way[*j].place as usize == k).collect();
            let v = if s.len() < 24 { 0.3 + 0.4 * (page % 2) as f32 } else { s.iter().position(|j| j >= i).unwrap_or(s.len() - 1) as f32 / s.len() as f32 };
            let a = if k == 0 { 0.0 } else { self.ends[k - 1] };
            (mix(a, self.ends[k], v.clamp(0.12, 0.88)), *page)
        }).collect();
        pages.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (u, page) in pages {
            let u = u.max(last + 0.022).min(WAY);
            last = u;
            let i = (u * (N - 1) as f32) as usize;
            let (p, t, n) = knot(u);
            let side = if page % 2 == 0 { 1.0 } else { -1.0 };
            let out = (n * 0.8 + t.cross(n) * 0.6 * side).normalize();
            self.pearls.push(Pearl { at: self.me[i].lerp(p, 0.4) + out * 3.6, u, page, place: page as usize / 2, r: 0.0, rung: false });
        }
    }
}
impl Line {
    /// How much of all this is still there for somebody who is about to go in: 1 .. 0.
    fn left(&self) -> f32 {
        1.0 - (1.0 - ease_in(0.1, 1.5, self.far - self.wide())) * ease_in(0.5, 0.9, self.open)
    }
    /// How large the opening is: a ball.
    fn wide(&self) -> f32 {
        2.3 * ease(self.open)
    }
}
impl World for Line {
    fn name(&self) -> &'static str {
        "line"
    }
    fn start(&self) -> (Vec3, Quat) {
        let (at, turn) = self.arrival();
        (at - turn * Vec3::Z * 8.0, turn)
    }
    fn arrival(&self) -> (Vec3, Quat) {
        let z = -self.dir;
        let x = Vec3::Y.cross(z).normalize();
        (Line::begin(), Quat::from_mat3(&glam::Mat3::from_cols(x, z.cross(x), z)))
    }
    fn tick(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        if c.outside {
            return;
        }
        if self.t == 0.0 {
            let trace = Trace::again(c.trace.way.clone(), c.trace.photos.clone(), vec![], vec![]);
            self.tied = Some(std::thread::spawn(move || Knot::tie(&trace)));
        }
        self.t += dt;
        if self.t > 1.0 && let Some(k) = self.tied.take() {
            self.k = k.join().unwrap_or_default();
        }
        self.far = c.me.at().distance(Line::begin());
        self.out = ease_in(80.0, 130.0, c.me.at().length());
        // (whoever visits the others may stay for a while. Then it takes them home)
        self.calm = if c.hands.wish == Vec3::ZERO { near(self.calm, 1.0, mix(0.5, 0.05, self.out), dt) } else { near(self.calm, 0.0, 4.0, dt) };
        let wave = self.wave();
        self.k.others.tick(dt, self.t, wave, c.me.at(), c.sung, c.cues);
        // ---- a point. Then it moves
        let was = self.head;
        let v = ((self.t - 3.5) / 34.0).clamp(0.0, 1.0);
        // (it starts slowly, and it hesitates at the end)
        let draws = WAY * (v + (TAU * v).sin() * -0.11);
        let closes = ease_in(41.0, 47.0, self.t);
        self.head = draws + (1.0 - WAY) * closes;
        for p in &mut self.k.pearls {
            if self.head > p.u && !p.rung {
                p.rung = true;
                c.cues.push(Cue::Note { step: [0, 4, 2, 5, 7, 4, 9, 7][p.place] + (p.page % 2) as i32 * 2, loud: 0.8, at: p.at, voice: Voice::Bell });
            }
            p.r = near(p.r, if p.rung { 1.75 } else { 0.0 }, 2.2, dt);
        }
        if was < 1.0 && self.head >= 1.0 {
            c.cues.push(Cue::Open(1.0));
        }
        if self.head >= 1.0 {
            // ---- and the light runs on: along oneself, and then along the other one, and then along oneself
            self.run += dt / LAP;
            self.k.others.answer(self.wave(), c.me.at(), c.cues);
            // (first one sees all of it, and hears it. Then there is a way in)
            if self.run * LAP > 6.5 {
                self.open = near(self.open, 1.0, 0.8, dt);
            }
        }
        c.guide.shine = 0.0;
        if let Some(p) = self.k.guide.get(((self.head * (N - 1) as f32) as usize).min(N - 1)) {
            c.guide.goal = *p;
        }
    }
    fn paint(&self, f: &mut Frame) {
        f.time = self.t;
        let out = ease_in(3.0, 40.0, self.t);
        f.w[0] = Vec4::new(mix(34.0, FAR, out), self.open, self.k.pearls.len() as f32, ease_in(3.0, 8.0, self.t));
        // (whoever flies about is not held)
        f.w[2] = self.dir.extend(ease_in(4.0, 10.0, self.t) * self.calm);
        f.w[1] = Line::begin().extend(ease_in(0.5, 1.0, self.open) * mix(1.0, self.calm.max(0.12), self.out));
        for (i, p) in self.k.pearls.iter().take(16).enumerate() {
            f.w[8 + i] = p.at.extend(p.r);
            f.w[24 + i] = Vec4::new(p.page as f32, HUES[p.place], 0.0, 0.0);
        }
    }
    fn told(&self) -> [f32; 16] {
        let mut t = [0.0; 16];
        let i = ((self.head * (N - 1) as f32) as usize).min(N - 1);
        // (in which place the line is, and how far through it)
        let k = self.k.ends.iter().position(|e| self.head < *e).unwrap_or(8);
        let a = if k == 0 { 0.0 } else { self.k.ends.get(k - 1).copied().unwrap_or(1.0) };
        let b = self.k.ends.get(k).copied().unwrap_or(a + 1.0);
        let high = |p: &[Vec3]| p.get(i).map_or(0.0, |p| p.y);
        t[..7].copy_from_slice(&[self.t, self.head, k as f32 + (self.head - a) / (b - a).max(1e-3), self.run * LAP, self.open, high(&self.k.me), high(&self.k.guide)]);
        t
    }
    fn bands(&self, way: &mut Vec<Vec4>, bands: &mut Vec<Band>) {
        if self.k.me.is_empty() {
            return;
        }
        let firsts = bands.len();
        let seen = ((self.head * (N - 1) as f32) as usize).min(N - 1);
        if seen < 2 {
            return;
        }
        for (who, pts) in [&self.k.me, &self.k.guide].into_iter().enumerate() {
            let first = way.len() as u32;
            way.extend(pts[..=seen].iter().enumerate().map(|(i, p)| {
                // thin where it is being drawn, thick where somebody sang
                let tip = ((seen - i) as f32 / (14.0 * FINE)).min(1.0) * if self.head < 1.0 || who == 1 { (i as f32 / (22.0 * FINE)).min(1.0) } else { 1.0 };
                p.extend((0.12 + 0.88 * tip) * if who == 0 { self.k.beads[i] } else { 1.0 })
            }));
            let all = (first, first + seen as u32);
            let mut a = 0;
            for (k, e) in self.k.ends.iter().chain(&[1.0]).enumerate() {
                let b = ((e * N as f32) as usize).min(seen);
                if b > a + 1 {
                    // (from the colour of one place into that of the next)
                    let (from, to) = (if k < 8 { HUES[k] } else { HUES[7] }, HUES.get(k + 1).copied().unwrap_or(0.17));
                    let to = to + (from - to).round();
                    let long = ((e * N as f32) as usize).saturating_sub(a).max(1) as f32;
                    let (hue, turn, bright) = if who == 0 { (from, (to - from) / long, 1.5) } else { (0.17, 0.0, 0.75) };
                    let bright = bright * (1.0 + 0.7 * self.k.others.home);
                    let (first, n) = (first + a as u32, (b - a + 1) as u32);
                    let b = Band { first, n, width: 0.17, bright, hue, turn, fine: 2, all, ..Default::default() };
                    bands.push(b.rounded(self.k.apart));
                    bands.push(Band { width: 0.85, bright: bright * 0.09, ..b }.rounded(self.k.apart));
                }
                a = b;
            }
        }
        // ---- the fine ones turn around them
        let (s, c) = (0.3 * self.t).sin_cos();
        for (k, fine) in self.k.fine.iter().enumerate() {
            let first = way.len() as u32;
            let pts = if k < 4 { &self.k.me } else { &self.k.guide };
            way.extend(pts[..=seen].iter().zip(fine).enumerate().map(|(i, (p, (u, v)))| {
                let ends = (i as f32 / (40.0 * FINE)).min(1.0).min((seen - i) as f32 / (30.0 * FINE));
                (*p + (*u * c + *v * s) * ends).extend(ends)
            }));
            bands.push(Band { first, n: seen as u32 + 1, width: 0.03, bright: 0.75, hue: if k < 4 { 0.62 + 0.09 * k as f32 } else { 0.14 }, turn: 0.0006 / FINE, fine: 4, ..Default::default() }.rounded(0.2));
        }
        // ---- everybody else
        self.k.others.bands(self.t, self.wave(), way, bands);
        // ---- the light that runs through both
        if self.run > 0.0 {
            let on = ease(self.run * LAP / 2.0);
            for lap in [0.0f32, 0.5] {
                let at = (self.run * 0.5 + lap).fract() * 2.0;
                let first = way.len() as u32;
                let long = 0.10;
                let mut n = 0;
                for i in 0..300 {
                    let u = at - long * (1.0 - i as f32 / 299.0);
                    let u = u.rem_euclid(2.0);
                    let (pts, u) = if u < 1.0 { (&self.k.me, u) } else { (&self.k.guide, u - 1.0) };
                    let x = u * (N - 1) as f32;
                    let k = (x as usize).min(N - 2);
                    way.push(pts[k].lerp(pts[k + 1], x - k as f32).extend(i as f32 / 299.0));
                    n += 1;
                }
                bands.push(Band { first, n, width: 0.42, bright: 5.0 * on, hue: 0.16, fine: 2, ..Default::default() }.rounded(self.k.apart * 1.33));
            }
        }
        // (whoever goes in leaves all of it behind: it fades, or it would be gone from one picture to the next)
        for b in &mut bands[firsts..] {
            b.bright *= self.left();
        }
    }
    fn motes(&self, out: &mut Vec<Mote>) {
        // the point all of it comes from: it beats twice before it goes
        let beat = |t: f32| (-t.max(0.0) * 3.0).exp() * (t * 11.0).clamp(0.0, 1.0);
        let pulse = beat(self.t - 1.2) + beat(self.t - 2.4);
        let p = Line::begin();
        out.push(Mote { at: p, size: 0.35 * (1.0 + pulse), col: Vec3::new(1.0, 0.86, 0.66) * (2.0 + 4.0 * pulse) * (1.0 - self.open), kind: 1.0, ..Default::default() });
        self.k.others.motes(self.t, self.wave(), out);
        for m in out.iter_mut() {
            m.col *= if m.kind > 1.5 { Vec3::new(1.0, self.left(), 1.0) } else { Vec3::splat(self.left()) };
        }
        // (where the two have met they become very large, and are gone)
        let met = ease(self.run * LAP / 2.2);
        if self.k.me.is_empty() || self.head <= 0.0 || met >= 1.0 {
            return;
        }
        let i = ((self.head * (N - 1) as f32) as usize).min(N - 1);
        let on = ease_in(3.5, 5.0, self.t);
        let both = (1.0 - ease_in(0.96, 1.0, self.head) * 0.6) * (1.0 - met);
        let large = 1.0 + 2.5 * met;
        out.push(Mote { at: self.k.me[i], size: 1.3 * large, col: Vec3::new(0.60, 1.2 * on * both, 0.0), kind: 2.0, seed: 3.0, mood: 0.4, voice: 0.2, turn: self.t * 0.6 });
        out.push(Mote { at: self.k.guide[i], size: 1.2 * large, col: Vec3::new(0.16, 0.9 * on * both, 0.0), kind: 2.0, seed: 1.0, mood: 0.4, voice: 0.2, turn: -self.t * 0.5 });
    }
    fn door(&self) -> Option<Door> {
        (self.open > 0.02).then(|| Door { kind: 5.0, at: Line::begin(), turn: self.arrival().1, wide: self.wide(), open: 1.0, scale: 0.55, ..Default::default() })
    }
    fn next(&self) -> Option<&'static str> {
        Some("hello")
    }
    fn eye(&self, e: &mut Eye) {
        e.shine = 0.11;
        e.melt[0] *= 0.2;
    }
    fn step(&self, s: &mut Step) {
        s.weight = 0.0;
        s.ups = 2.0;
        // (nobody flies past the beginning. And whoever arrives with the key still down does not fly through the point before it has
        // moved: all of it would happen behind them)
        s.speed = mix(13.0, (self.far * 0.8).clamp(3.0, 13.0), self.open) * mix(1.0, 1.7, self.out) * ease_in(4.0, 9.0, self.t);
        s.grip = mix(2.0, 4.0, self.open);
        s.drag = mix(0.9, 2.0, self.open);
        s.radius = 0.4;
    }
}
#[test]
fn it_is_one_line() {
    // where the knot closes, the end of the one thread is the beginning of the other
    let l = Knot::tie(&Trace::default());
    let (a, b) = (l.me[N - 1].distance(l.guide[0]), l.guide[N - 1].distance(l.me[0]));
    assert!(a < 0.05 && b < 0.05, "{a} {b}");
    assert!((Line::begin() - l.me[0]).length() < 0.05);
    let _ = PI;
}
#[test]
fn it_has_no_corners() {
    let t = std::time::Instant::now();
    let l = Knot::tie(&Trace::default());
    let took = t.elapsed().as_secs_f64() * 1e3;
    for (who, p) in [("me", &l.me), ("guide", &l.guide)] {
        let bend = p.windows(3).map(|w| (w[1] - w[0]).angle_between(w[2] - w[1]).to_degrees()).fold(0.0, f32::max);
        let far = p.windows(2).map(|w| w[0].distance(w[1])).fold(0.0, f32::max);
        println!("{who}: at most {bend:.1} degrees from one piece to the next, at most {far:.3} m long; woven in {took:.2} ms");
        assert!(bend < 25.0, "{who} {bend}");
    }
}
