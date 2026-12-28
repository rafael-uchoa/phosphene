//! Strong patterns are what this is all about, but nothing may flash. This counts what the web's guidelines for people with
//! photosensitive epilepsy count (WCAG 2.3.1): how often a quarter or more of any tenth degrees of what one sees becomes brighter
//! by a tenth of white, and darker again, at the same time. More than three times within a second is too often. The same for a
//! strong red that comes and goes.
use std::collections::VecDeque;

pub const SIZE: (usize, usize) = (320, 180);
const CELL: usize = 10;
const COLS: usize = SIZE.0 / CELL;
const ROWS: usize = SIZE.1 / CELL;
/// ten degrees: a third of the picture each way
const FIELD: (usize, usize) = (COLS / 3 + 1, ROWS / 3);

/// Something that goes up and down; how far it has to go to count.
#[derive(Clone, Copy, Default)]
struct Turn {
    top: f32,
    way: i32,
    /// when it last went up and down by that much
    at: [f32; 2],
}
impl Turn {
    fn go(&mut self, v: f32, least: f32, counts: bool, t: f32) {
        if self.way == 0 {
            (self.top, self.way, self.at) = (v, 1, [-9.0; 2]);
        }
        if (v - self.top) * self.way as f32 >= 0.0 {
            // further in the same direction
            self.top = v;
        } else if (v - self.top).abs() > least {
            self.way = -self.way;
            self.top = v;
            if counts {
                self.at[(self.way < 0) as usize] = t;
            }
        }
    }
}
#[derive(Clone, Default)]
struct Field {
    way: i32,
    when: VecDeque<f32>,
}
pub struct Flicker {
    light: Vec<f32>,
    cells: Vec<[Turn; 2]>,
    fields: Vec<[Field; 2]>,
}
/// what one picture adds to it
#[derive(Clone, Copy, Default)]
pub struct Told {
    /// flashes within the last second, wherever there are most of them
    pub most: usize,
    /// how much of the picture has too many
    pub bad: f32,
}
impl Flicker {
    pub fn new() -> Self {
        let n = (COLS - FIELD.0 + 1) * (ROWS - FIELD.1 + 1);
        Flicker { light: (0..256).map(|v| (v as f32 / 255.0).powf(2.2)).collect(), cells: vec![Default::default(); COLS * ROWS], fields: vec![Default::default(); n] }
    }
    pub fn look(&mut self, img: &[u8], t: f32) -> Told {
        for (i, c) in self.cells.iter_mut().enumerate() {
            let (cx, cy) = (i % COLS * CELL, i / COLS * CELL);
            let mut s = [0.0f32; 3];
            for y in cy..cy + CELL {
                for q in img[(y * SIZE.0 + cx) * 4..][..CELL * 4].chunks_exact(4) {
                    (0..3).for_each(|k| s[k] += self.light[q[k] as usize]);
                }
            }
            let [r, g, b] = s.map(|v| v / (CELL * CELL) as f32);
            let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let dark = l.min(c[0].top) < 0.8;
            c[0].go(l, 0.1, dark, t);
            let red = r / (r + g + b).max(1e-4) >= 0.8;
            c[1].go((r - g - b).max(0.0), 0.0625, red || c[1].way > 0, t);
        }
        let (mut told, across) = (Told::default(), COLS - FIELD.0 + 1);
        let n = self.fields.len();
        for (i, f) in self.fields.iter_mut().enumerate() {
            let (x, y) = (i % across, i / across);
            let mut much = 0;
            for (k, f) in f.iter_mut().enumerate() {
                // how many of the cells in it became brighter, or darker, at about the same time. (Something with a pattern goes by:
                // here it becomes brighter, there darker, and nothing flashes. What counts is how many more there are of one kind)
                let mut n = [0; 2];
                for c in (y..y + FIELD.1).flat_map(|y| &self.cells[y * COLS + x..][..FIELD.0]) {
                    (0..2).for_each(|w| n[w] += (t - c[k].at[w] < 0.05) as usize);
                }
                let more = n[0] as i32 - n[1] as i32;
                if more.unsigned_abs() as usize * 4 >= FIELD.0 * FIELD.1 && f.way != more.signum() {
                    f.way = more.signum();
                    f.when.push_back(t);
                }
                while f.when.front().is_some_and(|w| *w < t - 1.0) {
                    f.when.pop_front();
                }
                much = much.max(f.when.len());
            }
            // (there and back is one flash)
            told.most = told.most.max(much / 2);
            told.bad += (much > 6) as i32 as f32 / n as f32;
        }
        told
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn watch(f: impl Fn(f32, usize, usize) -> [f32; 3]) -> usize {
        let (mut k, mut most) = (Flicker::new(), 0);
        for n in 0..180 {
            let t = n as f32 / 60.0;
            let img: Vec<u8> = (0..SIZE.0 * SIZE.1).flat_map(|i| f(t, i % SIZE.0, i / SIZE.0).map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8).into_iter().chain([255])).collect();
            most = most.max(k.look(&img, t).most);
        }
        most
    }
    #[test]
    fn sees_what_flashes_and_nothing_else() {
        let wave = |t: f32, hz: f32| 0.5 + 0.5 * (t * hz * std::f32::consts::TAU).sin();
        let grey = |v: f32| [v; 3];
        // all of it, five times a second; only twice; hardly at all
        assert!((4..=6).contains(&watch(|t, _, _| grey(0.4 * wave(t, 5.0)))));
        assert!(watch(|t, _, _| grey(0.4 * wave(t, 2.0))) <= 2);
        assert_eq!(watch(|t, _, _| grey(0.3 + 0.08 * wave(t, 5.0))), 0);
        // a corner of a sixth each way is a quarter of ten degrees; a small spot is not
        assert!(watch(|t, x, y| grey(if x < 70 && y < 40 { 0.4 * wave(t, 5.0) } else { 0.1 })) >= 4);
        assert_eq!(watch(|t, x, y| grey(if x < 30 && y < 30 { 0.4 * wave(t, 5.0) } else { 0.1 })), 0);
        // red that hardly shines
        assert!(watch(|t, _, _| [0.3 * wave(t, 5.0), 0.0, 0.0]) >= 4);
        // stripes that go by: somewhere it is always becoming brighter, somewhere darker
        assert!(watch(|t, x, _| grey(0.4 * wave(t + x as f32 / 160.0, 2.0))) <= 2);
        assert_eq!(watch(|t, x, y| grey(0.4 * wave(t + (x + y) as f32 / 240.0, 6.0))), 0);
    }
}
