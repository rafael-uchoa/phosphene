//! Does anything jump? Whatever moves changes the picture a little from one to the next, about as much as before and as much as
//! after. Something that jumps, pops up, is suddenly gone, or a seam between two places, changes it once, and much more than that.
use super::flicker::SIZE;
use std::collections::VecDeque;

const CELL: usize = 20;
const COLS: usize = SIZE.0 / CELL;
const ROWS: usize = SIZE.1 / CELL;
/// so many pictures before and after are looked at
const NEAR: usize = 4;
/// how much more than that a change has to be
const MUCH: (f32, f32) = (2.2, 5.0);

struct Look {
    t: f32,
    img: Vec<u8>,
    /// how much each part of it has changed since the last picture, in steps of 255
    new: Vec<f32>,
}
#[derive(Default)]
pub struct Jumps {
    last: VecDeque<Look>,
}
/// a jump: when, how much of the picture, how much it changed there at most and how much it did before and after, the two pictures
pub struct Jump {
    pub t: f32,
    pub much: f32,
    pub by: f32,
    pub usual: f32,
    pub at: (usize, usize),
    pub pics: [Vec<u8>; 2],
}
impl Jumps {
    pub fn look(&mut self, img: Vec<u8>, t: f32) -> Option<Jump> {
        let new = match self.last.back() {
            Some(l) => (0..COLS * ROWS).map(|i| change(&l.img, &img, i % COLS, i / COLS)).collect(),
            None => vec![0.0; COLS * ROWS],
        };
        self.last.push_back(Look { t, img, new });
        if self.last.len() < NEAR * 2 + 2 {
            return None;
        }
        // (the first one is only there for its picture)
        let l = &self.last;
        let (mid, mut n, mut worst) = (NEAR + 1, 0, (0.0f32, 0.0f32, 0));
        for c in 0..COLS * ROWS {
            // here, shortly before and after; and next to it. (An edge that goes by is there one picture earlier, or later)
            let (x, y) = (c % COLS, c / COLS);
            let mut most: [f32; NEAR * 2 + 2] = [0.0; NEAR * 2 + 2];
            for k in (1..=NEAR * 2 + 1).filter(|k| *k != mid) {
                most[k] = l[k].new[c];
                if k.abs_diff(mid) < 3 {
                    for (u, v) in (x.saturating_sub(1)..(x + 2).min(COLS)).flat_map(|u| (y.saturating_sub(1)..(y + 2).min(ROWS)).map(move |v| (u, v))) {
                        most[k] = most[k].max(l[k].new[v * COLS + u] * 0.8);
                    }
                }
            }
            // (the second largest: whatever is there for a single picture changes it twice, when it comes and when it goes)
            most.sort_by(|a, b| b.total_cmp(a));
            let (now, usual) = (l[mid].new[c], most[1]);
            if now > usual * MUCH.0 + MUCH.1 {
                n += 1;
                if now - usual > worst.0 - worst.1 {
                    worst = (now, usual, c);
                }
            }
        }
        let found = (n > 0).then(|| Jump { t: l[mid].t, much: n as f32 / (COLS * ROWS) as f32, by: worst.0, usual: worst.1, at: (worst.2 % COLS, worst.2 / COLS), pics: [l[mid - 1].img.clone(), l[mid].img.clone()] });
        self.last.pop_front();
        found
    }
}
fn change(a: &[u8], b: &[u8], x: usize, y: usize) -> f32 {
    let mut s = 0u32;
    for r in y * CELL..(y + 1) * CELL {
        let i = (r * SIZE.0 + x * CELL) * 4;
        s += a[i..i + CELL * 4].iter().zip(&b[i..i + CELL * 4]).map(|(p, q)| p.abs_diff(*q) as u32).sum::<u32>();
    }
    s as f32 / (CELL * CELL * 3) as f32
}
#[test]
fn sees_what_jumps_and_not_what_moves() {
    let run = |f: &dyn Fn(usize, usize, usize) -> u8| {
        let mut j = Jumps::default();
        (0..60).filter_map(|n| j.look((0..SIZE.0 * SIZE.1).flat_map(|i| { let v = f(n, i % SIZE.0, i / SIZE.0); [v, v, v, 255] }).collect(), n as f32)).map(|j| j.t as usize).collect::<Vec<_>>()
    };
    let wave = |x: usize, by: usize| (128.0 + 100.0 * ((x + by) as f32 * 0.1).sin()) as u8;
    // stripes that go by; the same, and once they leap; something small that is suddenly there
    assert!(run(&|n, x, _| wave(x, n * 2)).is_empty());
    assert_eq!(run(&|n, x, _| wave(x, n * 2 + if n > 30 { 25 } else { 0 })), [31]);
    assert_eq!(run(&|n, x, y| if n > 40 && x / 14 == 5 && y / 14 == 5 { 200 } else { 40 }), [41]);
    // and what is there for one picture only
    assert_eq!(run(&|n, _, _| if n == 20 { 90 } else { 60 }), [20, 21]);
}
