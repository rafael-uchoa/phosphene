//! Waves that are a whole crowd: every overtone is a narrow band of chance instead of a line. (Paul Nasca's idea.) They are made
//! once, when the game starts, repeat after nearly three seconds, and nobody can say where.
use super::dsp::*;

const BITS: u32 = 17;
pub const LONG: usize = 1 << BITS;
const FINE: u32 = 32 - BITS;

/// What kind of crowd.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    /// strings that one does not hear being bowed
    Warm,
    /// only every other overtone: hollow, like a reed far away
    Hollow,
    /// the rim of a glass
    Glass,
    /// mostly breath
    Air,
    /// many people: ah, and oo
    Ah,
    Oo,
    /// bright, for what shines
    Bright,
    /// a gong that never fades
    Metal,
}
const ALL: [Tone; 8] = [Tone::Warm, Tone::Hollow, Tone::Glass, Tone::Air, Tone::Ah, Tone::Oo, Tone::Bright, Tone::Metal];

pub struct Wave {
    d: Vec<f32>,
    base: f32,
}
impl Wave {
    /// `parts`: at how many times the ground tone something sounds, how loudly, how blurred (hundredths of a half tone)
    fn crowd(base: f32, seed: u32, parts: &[(f32, f32, f32)]) -> Wave {
        let bin = RATE / LONG as f32;
        let mut re = vec![0.0f32; LONG];
        let mut im = vec![0.0f32; LONG];
        for &(r, loud, blur) in parts {
            let hz = base * r;
            if hz > 15_000.0 || loud < 1e-5 {
                continue;
            }
            let wide = ((cents(blur) - 1.0) * hz).max(bin * 0.6);
            let (a, b) = (((hz - wide * 3.0) / bin).max(1.0) as usize, ((hz + wide * 3.0) / bin) as usize + 1);
            // (as loud however wide it is)
            let k = loud * (bin / wide).sqrt();
            for i in a..b.min(LONG / 2 - 1) {
                let x = (i as f32 * bin - hz) / wide;
                re[i] += k * (-x * x).exp();
            }
        }
        let mut dice = Dice(seed | 1);
        for i in 1..LONG / 2 {
            let a = dice.roll();
            let v = re[i];
            (re[i], im[i]) = (v * sin1(a + 0.25), v * sin1(a));
            (re[LONG - i], im[LONG - i]) = (re[i], -im[i]);
        }
        fft(&mut re, &mut im);
        let rms = (re.iter().map(|v| v * v).sum::<f32>() / LONG as f32).sqrt().max(1e-9);
        re.iter_mut().for_each(|v| *v *= 0.25 / rms);
        // (what comes before the beginning and after the end is known, and nobody has to ask)
        let mut d = Vec::with_capacity(LONG + 3);
        d.push(re[LONG - 1]);
        d.extend_from_slice(&re);
        d.extend([re[0], re[1]]);
        Wave { d, base }
    }
    #[inline(always)]
    pub fn step(&self, hz: f32) -> u32 {
        (hz / self.base * (1u32 << FINE) as f32) as u32
    }
    #[inline(always)]
    pub fn read(&self, pos: u32) -> f32 {
        let i = (pos >> FINE) as usize;
        let f = (pos & ((1 << FINE) - 1)) as f32 * (1.0 / (1u32 << FINE) as f32);
        // SAFETY: i is below LONG, and there are three more
        let (a, b, c, d) = unsafe { (*self.d.get_unchecked(i), *self.d.get_unchecked(i + 1), *self.d.get_unchecked(i + 2), *self.d.get_unchecked(i + 3)) };
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
        ((c3 * f + c2) * f + c1) * f + b
    }
}
/// How a mouth colours what comes out of the throat: where it rings, how wide, how loudly.
fn mouth(hz: f32, m: &[(f32, f32, f32)]) -> f32 {
    m.iter().map(|&(f, w, a)| a / (1.0 + ((hz - f) / w).powi(2))).sum::<f32>() + 0.012
}
fn recipe(t: Tone, base: f32) -> Vec<(f32, f32, f32)> {
    let n = |f: &dyn Fn(f32) -> (f32, f32)| (1..=((14_000.0 / base) as usize).min(160)).map(|k| { let (a, b) = f(k as f32); (k as f32, a, b) }).collect::<Vec<_>>();
    match t {
        Tone::Warm => n(&|k| (k.powf(-1.55) * (1.0 + 0.35 * (k * 2.1).sin()) * (-k * base / 5200.0).exp(), 16.0 + 1.2 * k.min(14.0))),
        Tone::Hollow => n(&|k| (k.powf(-1.35) * if k as i32 % 2 == 1 { 1.0 } else { 0.07 } * (-k * base / 3000.0).exp(), 11.0 + 0.9 * k.min(14.0))),
        Tone::Glass => vec![(1.0, 1.0, 7.0), (2.0, 0.16, 6.0), (2.76, 0.10, 9.0), (3.0, 0.05, 6.0), (4.07, 0.035, 9.0), (5.40, 0.03, 12.0), (8.93, 0.012, 14.0)],
        Tone::Air => n(&|k| (k.powf(-0.9) * (-k * base / 4200.0).exp(), 85.0 + 5.0 * k.min(12.0))),
        // (a man's mouth, a woman's, a child's: the higher the voice, the smaller)
        Tone::Ah => {
            let s = (base / 180.0).powf(0.16);
            n(&|k| (k.powf(-0.85) * mouth(k * base, &[(700.0 * s, 95.0, 1.0), (1130.0 * s, 110.0, 0.62), (2700.0 * s, 190.0, 0.22), (3400.0 * s, 260.0, 0.13)]), 15.0 + 0.8 * k.min(14.0)))
        }
        Tone::Oo => {
            let s = (base / 180.0).powf(0.16);
            n(&|k| (k.powf(-0.95) * mouth(k * base, &[(330.0 * s, 85.0, 1.0), (720.0 * s, 95.0, 0.28), (2500.0 * s, 200.0, 0.035)]), 14.0 + 0.8 * k.min(14.0)))
        }
        Tone::Bright => n(&|k| (k.powf(-0.95) * (-k * base / 7000.0).exp(), 13.0 + 0.7 * k.min(20.0))),
        Tone::Metal => vec![(0.5, 0.5, 9.0), (1.0, 1.0, 10.0), (1.19, 0.45, 12.0), (1.56, 0.42, 12.0), (2.0, 0.55, 10.0), (2.51, 0.32, 14.0), (2.66, 0.28, 14.0), (3.01, 0.22, 12.0), (4.1, 0.16, 16.0), (5.43, 0.10, 18.0), (6.79, 0.06, 20.0), (8.21, 0.04, 22.0)],
    }
}
/// All crowds, each at several heights.
pub struct Waves {
    all: Vec<Vec<Wave>>,
}
/// From one height to the next: a fifth and a bit.
const FIRST: f32 = 62.0;
const APART: f32 = 1.72;
fn heights(t: Tone) -> usize {
    if matches!(t, Tone::Glass | Tone::Metal) { 5 } else { 7 }
}
impl Waves {
    pub fn new() -> Waves {
        let jobs: Vec<(usize, usize)> = ALL.iter().enumerate().flat_map(|(i, t)| (0..heights(*t)).map(move |k| (i, k))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let made = std::sync::Mutex::new(vec![]);
        std::thread::scope(|s| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get() / 2).clamp(2, 8) {
                s.spawn(|| {
                    loop {
                        let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(i, k)) = jobs.get(j) else { return };
                        let base = FIRST * APART.powi(k as i32);
                        let w = Wave::crowd(base, (i * 7919 + k * 104_729 + 12_345) as u32, &recipe(ALL[i], base));
                        made.lock().unwrap_or_else(|e| e.into_inner()).push((i, k, w));
                    }
                });
            }
        });
        let mut made = made.into_inner().unwrap_or_else(|e| e.into_inner());
        made.sort_by_key(|m| (m.0, m.1));
        let mut all: Vec<Vec<Wave>> = ALL.iter().map(|_| vec![]).collect();
        for (i, _, w) in made {
            all[i].push(w);
        }
        Waves { all }
    }
    /// The two that are nearest in height, and how much of the second one.
    #[inline(always)]
    pub fn of(&self, t: Tone, hz: f32) -> (&Wave, &Wave, f32) {
        let l = &self.all[t as usize];
        let x = ((hz / FIRST).ln() / APART.ln()).clamp(0.0, (l.len() - 1) as f32);
        let i = (x as usize).min(l.len() - 2);
        // (mostly one of them: only where they meet there are two)
        (&l[i], &l[i + 1], ease(0.3, 0.7, x - i as f32))
    }
}
