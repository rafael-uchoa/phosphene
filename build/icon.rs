//! The icon: what one sees with closed eyes, at nine sizes. It is computed like everything else here.
use std::f32::consts::TAU;

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// As in the shaders: lightness, strength, hue in turns.
fn lch(l: f32, c: f32, h: f32) -> [f32; 3] {
    let (a, b) = (c * (h * TAU).cos(), c * (h * TAU).sin());
    let cube = |v: f32| v * v * v;
    let (x, y, z) = (cube(l + 0.396_337_78 * a + 0.215_803_76 * b), cube(l - 0.105_561_346 * a - 0.063_854_17 * b), cube(l - 0.089_484_18 * a - 1.291_485_5 * b));
    [4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_93 * z, -1.268_438 * x + 2.609_757_4 * y - 0.341_319_4 * z, -0.004_196_086 * x - 0.703_418_6 * y + 1.707_614_7 * z].map(|v| v.max(0.0))
}
/// The light at one spot, -1..1. The small ones have fewer arms, and thicker ones.
fn light(u: f32, v: f32, small: bool) -> [f32; 3] {
    let (r, th) = (u.hypot(v) / 0.97, v.atan2(u) / TAU);
    let (arms, wound, thin, rim, heart) = if small { (6.0, 1.35, 2.0, 0.075, 0.20) } else { (9.0, 2.1, 3.5, 0.045, 0.15) };
    let mut c = lch(0.13 + 0.13 * ease(1.0, 0.2, r), 0.10, 0.80 - 0.05 * r);
    let mut add = |l: [f32; 3], much: f32| (0..3).for_each(|i| c[i] += l[i] * much);
    let (turn, hue) = (wound * (r + 0.10).ln(), 1.12 - 0.62 * ease(0.15, 0.85, r));
    let there = ease(0.10, 0.30, r) * ease(0.88, 0.55, r);
    let arm = |k: f32| 0.5 + 0.5 * (TAU * (k * arms * th + turn)).cos();
    add(lch(0.80, 0.17, hue), arm(1.0).powf(thin) * there * 1.25);
    // others, finer, wound the other way
    if !small {
        add(lch(0.72, 0.16, hue + 0.33), arm(-1.0).powi(5) * there * 0.35);
    }
    let bell = |x: f32, w: f32| (-(x / w) * (x / w)).exp();
    add(lch(0.80, 0.16, 0.55 + th), bell(r - 0.90, rim));
    add(lch(0.97, 0.05, 0.18), bell(r, heart) * 2.2 + bell(r, 0.34) * 0.35);
    c
}
/// As Windows wants it inside of an icon: a bitmap from the bottom up, blue first, and an empty mask behind it.
fn picture(n: usize) -> Vec<u8> {
    let fine = if n > 64 { 4 } else { 8 };
    let mut o = vec![];
    for v in [40, n as u32, 2 * n as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        o.extend(v.to_le_bytes());
    }
    let m = (n * fine) as f32;
    for y in 0..n {
        for x in 0..n {
            let (mut c, mut a) = ([0.0; 3], 0.0);
            for k in 0..fine * fine {
                let at = |p: usize, q: usize| ((p * fine + q) as f32 + 0.5) / m * 2.0 - 1.0;
                let (u, v) = (at(x, k % fine), at(y, k / fine));
                let part = ((1.0 - u.hypot(v) / 0.97) * m * 0.25 + 0.5).clamp(0.0, 1.0);
                if part > 0.0 {
                    let l = light(u, v, n <= 32);
                    (0..3).for_each(|i| c[i] += l[i] * part);
                    a += part;
                }
            }
            for i in [2, 1, 0] {
                let l = 1.0 - (-1.35 * c[i] / a.max(1e-3)).exp();
                o.push(((if l < 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 }) * 255.0 + 0.5) as u8);
            }
            o.push((a / (fine * fine) as f32 * 255.0 + 0.5) as u8);
        }
    }
    o.resize(o.len() + n * n.div_ceil(32) * 4, 0);
    o
}
/// All sizes: how wide, and the picture.
pub fn all() -> Vec<(usize, Vec<u8>)> {
    [256, 128, 64, 48, 40, 32, 24, 20, 16].map(|n| (n, picture(n))).into()
}
