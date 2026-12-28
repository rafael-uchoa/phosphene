//! The small parts everything that sounds is made of.

pub const RATE: f32 = 48_000.0;
/// So many samples are made in one go; decisions are taken once for all of them (every 1.3 thousandths of a second).
pub const BLOCK: usize = 64;
pub const STEP: f32 = BLOCK as f32 / RATE;

/// Sine of so many whole turns.
#[inline(always)]
pub fn sin1(x: f32) -> f32 {
    let x = x - x.round_ties_even();
    let y = if x.abs() > 0.25 { 0.5f32.copysign(x) - x } else { x };
    let z = y * y;
    y * (std::f32::consts::TAU + z * (-41.341_68 + z * (81.602_23 + z * (-76.575_6 + z * 39.710_9))))
}
/// How much of the way is done in one sample when all of it takes about so many seconds.
pub fn pace(seconds: f32) -> f32 {
    1.0 - (-1.0 / (seconds.max(1e-5) * RATE)).exp()
}
/// The same for a whole block.
pub fn pace_block(seconds: f32) -> f32 {
    1.0 - (-STEP / seconds.max(1e-5)).exp()
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let x = ((x - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// So many hundredths of a half tone up.
pub fn cents(c: f32) -> f32 {
    (c / 1200.0).exp2()
}

/// Noise, and everything that is left to chance.
#[derive(Clone)]
pub struct Dice(pub u32);
impl Dice {
    #[inline(always)]
    pub fn raw(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// 0..1
    #[inline(always)]
    pub fn roll(&mut self) -> f32 {
        (self.raw() >> 8) as f32 / 16_777_216.0
    }
    /// -1..1
    #[inline(always)]
    pub fn noise(&mut self) -> f32 {
        self.roll() * 2.0 - 1.0
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    pub fn pick<T: Copy>(&mut self, l: &[T]) -> T {
        l[(self.roll() * l.len() as f32) as usize % l.len()]
    }
}

/// Where a filter cuts, worked out once for many samples.
#[derive(Clone, Copy, Default)]
pub struct Cut {
    a1: f32,
    a2: f32,
    a3: f32,
    pub k: f32,
}
impl Cut {
    pub fn new(hz: f32, q: f32) -> Cut {
        let g = (std::f32::consts::PI * (hz / RATE).clamp(1e-5, 0.47)).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        Cut { a1, a2: g * a1, a3: g * g * a1, k }
    }
}
/// A filter that stays calm however fast it is turned.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    a: f32,
    b: f32,
}
impl Svf {
    /// what is below, and what is around it
    #[inline(always)]
    pub fn run(&mut self, c: &Cut, x: f32) -> (f32, f32) {
        let v3 = x - self.b;
        let v1 = c.a1 * self.a + c.a2 * v3;
        let v2 = self.b + c.a2 * self.a + c.a3 * v3;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        (v2, v1)
    }
    #[inline(always)]
    pub fn low(&mut self, c: &Cut, x: f32) -> f32 {
        self.run(c, x).0
    }
    #[inline(always)]
    pub fn band(&mut self, c: &Cut, x: f32) -> f32 {
        self.run(c, x).1 * c.k
    }
}
/// The simplest filter there is.
#[derive(Clone, Copy, Default)]
pub struct Soft(pub f32);
impl Soft {
    pub fn at(hz: f32) -> f32 {
        1.0 - (-std::f32::consts::TAU * hz / RATE).exp()
    }
    #[inline(always)]
    pub fn low(&mut self, k: f32, x: f32) -> f32 {
        self.0 += (x - self.0) * k;
        self.0
    }
    #[inline(always)]
    pub fn high(&mut self, k: f32, x: f32) -> f32 {
        x - self.low(k, x)
    }
}
/// Noise with the same strength in every octave: wind, breath, water.
#[derive(Clone)]
pub struct Pink {
    pub dice: Dice,
    b: [f32; 3],
}
impl Pink {
    pub fn new(seed: u32) -> Pink {
        Pink { dice: Dice(seed | 1), b: [0.0; 3] }
    }
    #[inline(always)]
    pub fn next(&mut self) -> f32 {
        let w = self.dice.noise();
        self.b[0] = 0.997_65 * self.b[0] + w * 0.099_046;
        self.b[1] = 0.963 * self.b[1] + w * 0.296_516_4;
        self.b[2] = 0.57 * self.b[2] + w * 1.052_691_3;
        (self.b[0] + self.b[1] + self.b[2] + w * 0.1848) * 0.25
    }
}

/// Turns waves into what they are made of, or the other way round. The length is a power of two.
pub fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = (i as u32).reverse_bits() >> (32 - bits);
        if (j as usize) > i {
            re.swap(i, j as usize);
            im.swap(i, j as usize);
        }
    }
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        // (one table for each size, in double: small errors add up to hiss)
        let tw: Vec<(f32, f32)> = (0..half).map(|k| { let a = std::f64::consts::TAU * k as f64 / len as f64; (a.cos() as f32, a.sin() as f32) }).collect();
        for s in (0..n).step_by(len) {
            let (ra, rb) = re[s..s + len].split_at_mut(half);
            let (ia, ib) = im[s..s + len].split_at_mut(half);
            for k in 0..half {
                let (c, d) = tw[k];
                let (x, y) = (rb[k] * c - ib[k] * d, rb[k] * d + ib[k] * c);
                (rb[k], ib[k]) = (ra[k] - x, ia[k] - y);
                (ra[k], ia[k]) = (ra[k] + x, ia[k] + y);
            }
        }
        len *= 2;
    }
}

/// A steady pulse. It says which of its beats fall into this block.
#[derive(Clone, Copy, Default)]
pub struct Clock {
    pub beat: f64,
    was: f64,
}
impl Clock {
    pub fn go(&mut self, beats: f32) {
        self.was = self.beat;
        self.beat += beats as f64;
    }
    /// The number of the step (so many to a beat) that begins now. Also backwards.
    pub fn on(&self, per: f32) -> Option<i64> {
        let (a, b) = ((self.was * per as f64).floor(), (self.beat * per as f64).floor());
        if b > a { Some(b as i64) } else if b < a { Some(a as i64) } else { None }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sines() {
        for i in -4000..4000 {
            let x = i as f32 / 997.0;
            assert!((sin1(x) - (x as f64 * std::f64::consts::TAU).sin() as f32).abs() < 2e-4, "{x}");
        }
    }
    #[test]
    fn waves_and_back() {
        let n = 1024;
        let mut re = vec![0.0; n];
        let mut im = vec![0.0; n];
        re[5] = 1.0;
        fft(&mut re, &mut im);
        for i in 0..n {
            assert!((re[i] - (std::f32::consts::TAU * 5.0 * i as f32 / n as f32).cos()).abs() < 1e-4);
        }
    }
    #[test]
    fn beats() {
        let mut c = Clock::default();
        let mut n = vec![];
        for _ in 0..1000 {
            c.go(0.01);
            n.extend(c.on(2.0));
        }
        assert!(n.len() == 20 || n.len() == 19, "{n:?}");
    }
}
