//! Letters made of single strokes: thin tubes of light, bent into shape. A small letter is one high and stands on zero.
use super::Mark;
use glam::{Vec2, Vec4};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// A line from here to there, or a part of a circle: middle, radius, from, to (in turns, against the clock, 0 is to the right).
#[derive(Clone, Copy)]
enum S {
    L(f32, f32, f32, f32),
    A(f32, f32, f32, f32, f32),
}
use S::*;
const O: S = A(0.5, 0.5, 0.5, 0.25, 1.25);

/// letter, width, strokes in the order a hand would make them
#[rustfmt::skip]
const LETTERS: &[(char, f32, &[S])] = &[
    ('a', 1.0, &[A(0.5, 0.5, 0.5, 0.0, 1.0), L(1.0, 1.0, 1.0, 0.0)]),
    ('b', 1.0, &[L(0.0, 1.62, 0.0, 0.0), A(0.5, 0.5, 0.5, 0.5, 1.5)]),
    ('c', 0.86, &[A(0.5, 0.5, 0.5, 0.125, 0.875)]),
    ('d', 1.0, &[A(0.5, 0.5, 0.5, 0.0, 1.0), L(1.0, 1.62, 1.0, 0.0)]),
    ('e', 1.0, &[L(0.0, 0.5, 1.0, 0.5), A(0.5, 0.5, 0.5, 0.0, 0.87)]),
    ('f', 0.52, &[A(0.52, 1.30, 0.32, 0.21, 0.5), L(0.20, 1.30, 0.20, 0.0), L(0.0, 1.0, 0.50, 1.0)]),
    ('g', 1.0, &[A(0.5, 0.5, 0.5, 0.0, 1.0), L(1.0, 1.0, 1.0, -0.12), A(0.5, -0.12, 0.5, 1.0, 0.60)]),
    ('h', 0.88, &[L(0.0, 1.62, 0.0, 0.0), A(0.44, 0.56, 0.44, 0.5, 0.0), L(0.88, 0.56, 0.88, 0.0)]),
    ('i', 0.0, &[L(0.0, 1.0, 0.0, 0.0), L(0.0, 1.45, 0.0, 1.451)]),
    ('j', 0.22, &[L(0.22, 1.0, 0.22, -0.20), A(-0.08, -0.20, 0.30, 1.0, 0.74), L(0.22, 1.45, 0.22, 1.451)]),
    ('k', 0.78, &[L(0.0, 1.62, 0.0, 0.0), L(0.74, 1.0, 0.0, 0.38), L(0.26, 0.60, 0.80, 0.0)]),
    ('l', 0.0, &[L(0.0, 1.62, 0.0, 0.0)]),
    ('m', 1.52, &[L(0.0, 1.0, 0.0, 0.0), A(0.38, 0.62, 0.38, 0.5, 0.0), L(0.76, 0.62, 0.76, 0.0), A(1.14, 0.62, 0.38, 0.5, 0.0), L(1.52, 0.62, 1.52, 0.0)]),
    ('n', 0.88, &[L(0.0, 1.0, 0.0, 0.0), A(0.44, 0.56, 0.44, 0.5, 0.0), L(0.88, 0.56, 0.88, 0.0)]),
    ('o', 1.0, &[O]),
    ('p', 1.0, &[L(0.0, 1.0, 0.0, -0.56), A(0.5, 0.5, 0.5, 0.5, -0.5)]),
    ('q', 1.0, &[A(0.5, 0.5, 0.5, 0.0, 1.0), L(1.0, 1.0, 1.0, -0.56)]),
    ('r', 0.56, &[L(0.0, 1.0, 0.0, 0.0), A(0.44, 0.56, 0.44, 0.5, 0.19)]),
    ('s', 0.62, &[A(0.31, 0.745, 0.255, 0.07, 0.75), A(0.31, 0.245, 0.245, 0.25, -0.43)]),
    ('t', 0.54, &[L(0.20, 1.40, 0.20, 0.32), A(0.52, 0.32, 0.32, 0.5, 0.76), L(0.0, 1.0, 0.52, 1.0)]),
    ('u', 0.88, &[L(0.0, 1.0, 0.0, 0.44), A(0.44, 0.44, 0.44, 0.5, 1.0), L(0.88, 1.0, 0.88, 0.0)]),
    ('v', 0.84, &[L(0.0, 1.0, 0.42, 0.0), L(0.42, 0.0, 0.84, 1.0)]),
    ('w', 1.36, &[L(0.0, 1.0, 0.34, 0.0), L(0.34, 0.0, 0.68, 1.0), L(0.68, 1.0, 1.02, 0.0), L(1.02, 0.0, 1.36, 1.0)]),
    ('x', 0.78, &[L(0.0, 1.0, 0.78, 0.0), L(0.78, 1.0, 0.0, 0.0)]),
    ('y', 0.84, &[L(0.0, 1.0, 0.42, 0.0), L(0.84, 1.0, 0.19, -0.56)]),
    ('z', 0.76, &[L(0.0, 1.0, 0.76, 1.0), L(0.76, 1.0, 0.0, 0.0), L(0.0, 0.0, 0.76, 0.0)]),
    ('0', 0.88, &[A(0.44, 1.02, 0.44, 0.0, 0.5), L(0.0, 1.02, 0.0, 0.44), A(0.44, 0.44, 0.44, 0.5, 1.0), L(0.88, 0.44, 0.88, 1.02)]),
    ('1', 0.42, &[L(0.0, 1.18, 0.42, 1.46), L(0.42, 1.46, 0.42, 0.0)]),
    ('2', 0.86, &[A(0.42, 1.04, 0.42, 0.45, -0.10), L(0.76, 0.793, 0.0, 0.0), L(0.0, 0.0, 0.86, 0.0)]),
    ('3', 0.82, &[A(0.38, 1.10, 0.36, 0.40, -0.25), A(0.38, 0.37, 0.37, 0.25, -0.40)]),
    ('4', 0.94, &[L(0.70, 0.0, 0.70, 1.46), L(0.70, 1.46, 0.0, 0.42), L(0.0, 0.42, 0.94, 0.42)]),
    ('5', 0.86, &[L(0.78, 1.46, 0.16, 1.46), L(0.16, 1.46, 0.085, 0.80), A(0.40, 0.46, 0.46, 0.36, -0.40)]),
    ('6', 0.90, &[L(0.66, 1.46, 0.07, 0.70), A(0.45, 0.45, 0.45, 0.42, 1.42)]),
    ('7', 0.84, &[L(0.0, 1.46, 0.84, 1.46), L(0.84, 1.46, 0.24, 0.0)]),
    ('8', 0.80, &[A(0.40, 1.10, 0.36, 0.75, -0.25), A(0.40, 0.37, 0.37, 0.25, 1.25)]),
    ('9', 0.90, &[A(0.45, 1.01, 0.45, -0.08, 0.92), L(0.83, 0.76, 0.24, 0.0)]),
    ('.', 0.0, &[L(0.0, 0.0, 0.0, 0.001)]),
    ('-', 0.46, &[L(0.0, 0.5, 0.46, 0.5)]),
    ('+', 0.60, &[L(0.0, 0.5, 0.60, 0.5), L(0.30, 0.8, 0.30, 0.2)]),
    ('/', 0.50, &[L(0.50, 1.5, 0.0, -0.2)]),
    ('%', 1.10, &[A(0.24, 1.18, 0.24, 0.0, 1.0), L(0.95, 1.46, 0.15, 0.0), A(0.86, 0.26, 0.24, 0.0, 1.0)]),
    ('<', 0.40, &[L(0.40, 1.0, 0.0, 0.5), L(0.0, 0.5, 0.40, 0.0)]),
    ('>', 0.40, &[L(0.0, 1.0, 0.40, 0.5), L(0.40, 0.5, 0.0, 0.0)]),
    // arrows
    ('\u{2191}', 0.70, &[L(0.35, 0.0, 0.35, 1.1), L(0.0, 0.75, 0.35, 1.1), L(0.35, 1.1, 0.70, 0.75)]),
    ('\u{2193}', 0.70, &[L(0.35, 1.1, 0.35, 0.0), L(0.0, 0.35, 0.35, 0.0), L(0.35, 0.0, 0.70, 0.35)]),
    ('\u{2190}', 1.10, &[L(1.1, 0.5, 0.0, 0.5), L(0.35, 0.85, 0.0, 0.5), L(0.0, 0.5, 0.35, 0.15)]),
    ('\u{2192}', 1.10, &[L(0.0, 0.5, 1.1, 0.5), L(0.75, 0.85, 1.1, 0.5), L(1.1, 0.5, 0.75, 0.15)]),
    // a mouse: only its body; its left ear pressed; its wheel
    ('\u{1}', 1.0, &[A(0.5, 1.0, 0.5, 0.0, 0.5), L(0.0, 1.0, 0.0, 0.2), A(0.5, 0.2, 0.5, 0.5, 1.0), L(1.0, 0.2, 1.0, 1.0), L(0.5, 1.22, 0.5, 0.98)]),
    ('\u{2}', 1.0, &[A(0.5, 1.0, 0.5, 0.0, 0.5), L(0.0, 1.0, 0.0, 0.2), A(0.5, 0.2, 0.5, 0.5, 1.0), L(1.0, 0.2, 1.0, 1.0), L(0.5, 1.5, 0.5, 0.72), L(0.0, 0.72, 1.0, 0.72), L(0.25, 1.06, 0.25, 0.97)]),
    ('\u{3}', 1.0, &[A(0.5, 1.0, 0.5, 0.0, 0.5), L(0.0, 1.0, 0.0, 0.2), A(0.5, 0.2, 0.5, 0.5, 1.0), L(1.0, 0.2, 1.0, 1.0), L(0.5, 1.22, 0.5, 0.86)]),
];
/// What is between two letters, and how wide nothing is.
const GAP: f32 = 0.46;
const NONE: f32 = 0.62;

#[derive(Clone, Copy)]
struct Letter {
    first: u32,
    n: u32,
    wide: f32,
}
struct Font {
    all: BTreeMap<char, Letter>,
    strokes: Vec<[f32; 8]>,
}
fn long(s: &S) -> f32 {
    match *s {
        L(a, b, c, d) => (c - a).hypot(d - b),
        A(_, _, r, a, b) => r * (b - a).abs() * std::f32::consts::TAU,
    }
}
static FONT: LazyLock<Font> = LazyLock::new(|| {
    let mut f = Font { all: BTreeMap::new(), strokes: vec![] };
    for (c, wide, l) in LETTERS {
        f.all.insert(*c, Letter { first: f.strokes.len() as u32, n: l.len() as u32, wide: *wide });
        // (the hand lifts for a moment between two strokes)
        let all: f32 = l.iter().map(|s| long(s) + 0.15).sum();
        let mut t = 0.0;
        for s in *l {
            let (a, b) = (t / all, (t + long(s)) / all);
            t += long(s) + 0.15;
            f.strokes.push(match *s {
                L(x, y, u, v) => [x, y, u, v, 0.0, a, b, 0.0],
                A(x, y, r, from, to) => [x, y, r, from, 1.0, a, b, to],
            });
        }
    }
    f
});
/// For the shader: two times four numbers for each stroke.
pub fn strokes() -> &'static [[f32; 8]] {
    &FONT.strokes
}
/// How wide a text is, in heights of a small letter.
pub fn wide(s: &str) -> f32 {
    let f = &*FONT;
    let w: f32 = s.chars().map(|c| f.all.get(&c.to_ascii_lowercase()).map_or(NONE, |l| l.wide + GAP)).sum();
    (w - GAP).max(0.0)
}
/// How a text looks.
#[derive(Clone, Copy)]
pub struct Pen {
    /// height of a small letter, half the width of a stroke, how far it shines, all in pixels
    pub size: f32,
    pub thick: f32,
    pub glow: f32,
    pub col: Vec4,
    /// 0..1: how much of it is written already
    pub done: f32,
}
/// Writes from `at` on to the right. `at` is on the line the letters stand on.
pub fn write(out: &mut Vec<Mark>, s: &str, at: Vec2, p: Pen) {
    if p.col.w <= 0.002 || p.done <= 0.0 {
        return;
    }
    let f = &*FONT;
    let n = s.chars().count() as f32;
    let mut x = at.x;
    for (i, c) in s.chars().enumerate() {
        let Some(l) = f.all.get(&c.to_ascii_lowercase()) else {
            x += NONE * p.size;
            continue;
        };
        // (each begins while the one before is still being written)
        let done = if p.done >= 1.0 { 1.0 } else { (p.done * (n + 3.0) - i as f32) / 4.0 };
        if done > 0.0 {
            out.push(Mark { a: [x, at.y], b: [p.size, done.min(1.0)], width: p.thick, soft: p.glow, kind: 4.0, more: (l.first * 32 + l.n) as f32, col: p.col });
        }
        x += (l.wide + GAP) * p.size;
    }
}
/// The same letters as chains of points, for writing into a place: where, and when it is written (0..1).
pub fn chains(s: &str) -> Vec<Vec<(Vec2, f32)>> {
    let f = &*FONT;
    let n = s.chars().count() as f32;
    let mut x = 0.0;
    let mut o = vec![];
    for (i, c) in s.chars().enumerate() {
        let Some(l) = f.all.get(&c.to_ascii_lowercase()) else {
            x += NONE;
            continue;
        };
        for s in &f.strokes[l.first as usize..(l.first + l.n) as usize] {
            let when = |t: f32| (i as f32 + 4.0 * (s[5] + (s[6] - s[5]) * t)) / (n + 3.0);
            let k = if s[4] < 0.5 { ((s[2] - s[0]).hypot(s[3] - s[1]) * 8.0) as i32 + 2 } else { ((s[7] - s[3]).abs() * 44.0) as i32 + 3 };
            o.push(
                (0..=k)
                    .map(|j| {
                        let t = j as f32 / k as f32;
                        let p = if s[4] < 0.5 {
                            Vec2::new(s[0], s[1]).lerp(Vec2::new(s[2], s[3]), t)
                        } else {
                            let a = (s[3] + (s[7] - s[3]) * t) * std::f32::consts::TAU;
                            Vec2::new(s[0], s[1]) + Vec2::new(a.cos(), a.sin()) * s[2]
                        };
                        (p + Vec2::new(x, 0.0), when(t))
                    })
                    .collect(),
            );
        }
        x += l.wide + GAP;
    }
    o
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everything_needed_is_there() {
        for c in "abcdefghijklmnopqrstuvwxyz0123456789.-+/%<>".chars() {
            assert!(FONT.all.contains_key(&c), "{c}");
        }
        assert!(FONT.strokes.len() < 1024 && FONT.all.values().all(|l| l.n < 32));
        assert!((wide("ll") - GAP).abs() < 1e-6);
        // strokes that belong together meet: every arc of an s ends where the next one begins
        let s = chains("s");
        assert!((s[0].last().unwrap().0 - s[1][0].0).length() < 0.02);
        assert!(chains("phosphene").iter().flatten().all(|p| (0.0..=1.0001).contains(&p.1)));
    }
}
