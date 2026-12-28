//! What one sees when one stops for a moment. A few words made of light, and a small light that points at one of them.
use super::hand::Nav;
use super::keep::{CAPS, SHARP, Settings};
use crate::game::{Want, ease, ease_in, near};
use crate::gfx::Mark;
use crate::gfx::ink::{self, Pen};
use crate::sys::win::key_name;
use glam::{Vec2, Vec3, Vec4};

pub const PLACES: [&str; 8] = ["eigengrau", "meadow", "reef", "city", "rooms", "nest", "day", "choir"];
const DIM: Vec3 = Vec3::new(0.36, 0.34, 0.54);
const LIT: Vec3 = Vec3::new(0.95, 0.88, 1.0);
const WARM: Vec3 = Vec3::new(1.0, 0.70, 0.34);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Main,
    Places,
    Settings,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Did {
    Nothing,
    Close,
    Go(u8),
    Leave,
}
/// What the menu has to know about everything else.
#[derive(Clone, Copy, Default)]
pub struct View {
    pub w: f32,
    pub h: f32,
    /// a bit for every place one has been to, and for every photograph there is
    pub seen: u32,
    pub pages: u32,
    pub place: u8,
    pub pad: bool,
}
impl View {
    /// So many pixels are a thousandth of the picture, more or less.
    fn u(&self) -> f32 {
        (self.h / 1080.0).min(self.w / 1500.0)
    }
}
pub struct Menu {
    pub open: bool,
    page: Page,
    pick: usize,
    /// 0..1: how much of it is there; seconds since this page was opened
    pub shown: f32,
    since: f32,
    warm: [f32; 12],
    light: (Vec2, Vec2),
    /// the pointer holds a slider
    held: bool,
    last: (i32, i32),
    /// sounds: 0 looked at, 1 chosen, 2 back
    pub taps: Vec<u8>,
    t: f32,
}
const ROWS: usize = 10;
impl Menu {
    pub fn new() -> Menu {
        Menu { open: false, page: Page::Main, pick: 0, shown: 0.0, since: 0.0, warm: [0.0; 12], light: (Vec2::ZERO, Vec2::ZERO), held: false, last: (-1, -1), taps: vec![], t: 0.0 }
    }
    pub fn open(&mut self) {
        if !self.open {
            self.open = true;
            self.turn_to(Page::Main, 0);
            self.taps.push(1);
        }
    }
    fn turn_to(&mut self, p: Page, pick: usize) {
        (self.page, self.pick, self.since, self.held) = (p, pick, 0.0, false);
        self.warm = [0.0; 12];
        self.light.1 = Vec2::ZERO;
    }
    fn count(&self) -> usize {
        match self.page {
            Page::Main => 4,
            Page::Places => 9,
            Page::Settings => ROWS,
        }
    }
    fn free(&self, i: usize, v: &View) -> bool {
        self.page != Page::Places || i == 8 || v.seen >> i & 1 != 0
    }
    /// The middle of an entry, and half its size.
    fn spot(&self, i: usize, v: &View) -> (Vec2, Vec2) {
        let (u, c) = (v.u(), Vec2::new(v.w, v.h) * 0.5);
        match self.page {
            Page::Main => (c + Vec2::new(0.0, (i as f32 - 1.5) * 72.0) * u, Vec2::new(190.0, 34.0) * u),
            Page::Places if i == 8 => (c + Vec2::new(0.0, 352.0) * u, Vec2::new(120.0, 30.0) * u),
            Page::Places => (c + Vec2::new((i % 4) as f32 * 250.0 - 375.0, (i / 4) as f32 * 262.0 - 170.0) * u, Vec2::splat(98.0) * u),
            Page::Settings => (c + Vec2::new(0.0, (i as f32 - (ROWS - 1) as f32 * 0.5) * 60.0 + if i == ROWS - 1 { 34.0 } else { 0.0 }) * u, Vec2::new(430.0, 29.0) * u),
        }
    }
    /// Where a slider begins and ends.
    fn rail(&self, i: usize, v: &View) -> (Vec2, f32) {
        let u = v.u();
        (self.spot(i, v).0 + Vec2::new(40.0 * u, 0.0), 300.0 * u)
    }
    fn part(s: &mut Settings, i: usize) -> Option<&mut f32> {
        match i {
            0 => Some(&mut s.mouse),
            2 => Some(&mut s.wide),
            3 => Some(&mut s.loud),
            4 => Some(&mut s.trip),
            _ => None,
        }
    }
    /// One step to one side.
    fn nudge(&mut self, i: usize, by: i32, s: &mut Settings) {
        if let Some(v) = Menu::part(s, i) {
            *v = ((*v * 20.0).round() + by as f32).clamp(0.0, 20.0) / 20.0;
        } else {
            match i {
                1 => s.flip = by > 0,
                5 => s.sharp = (s.sharp as i32 + by).clamp(0, SHARP.len() as i32 - 1) as u8,
                6 => s.vsync = by > 0,
                7 => {
                    let k = CAPS.iter().position(|c| *c == s.cap).unwrap_or(0) as i32;
                    s.cap = CAPS[(k + by).clamp(0, CAPS.len() as i32 - 1) as usize];
                }
                8 => s.full = by > 0,
                _ => return,
            }
        }
        self.taps.push(0);
    }
    fn back(&mut self) -> Did {
        self.taps.push(2);
        if self.page == Page::Main {
            return Did::Close;
        }
        let from = if self.page == Page::Places { 1 } else { 2 };
        self.turn_to(Page::Main, from);
        Did::Nothing
    }
    fn choose(&mut self, s: &mut Settings, v: &View) -> Did {
        let i = self.pick;
        if !self.free(i, v) {
            return Did::Nothing;
        }
        match (self.page, i) {
            (Page::Main, 0) => {
                self.taps.push(1);
                Did::Close
            }
            (Page::Main, 1) => {
                self.taps.push(1);
                self.turn_to(Page::Places, (v.place as usize).min(7));
                Did::Nothing
            }
            (Page::Main, 2) => {
                self.taps.push(1);
                self.turn_to(Page::Settings, 0);
                Did::Nothing
            }
            (Page::Main, _) => {
                self.taps.push(1);
                Did::Leave
            }
            (Page::Places, 8) | (Page::Settings, 9) => self.back(),
            (Page::Places, _) => {
                self.taps.push(1);
                Did::Go(i as u8)
            }
            (Page::Settings, 1 | 6 | 8) => {
                let on = match i {
                    1 => s.flip,
                    6 => s.vsync,
                    _ => s.full,
                };
                self.nudge(i, if on { -1 } else { 1 }, s);
                Did::Nothing
            }
            (Page::Settings, 5 | 7) => {
                // (from the last one back to the first)
                let last = if i == 5 { s.sharp as usize == SHARP.len() - 1 } else { s.cap == CAPS[CAPS.len() - 1] };
                self.nudge(i, if last { -99 } else { 1 }, s);
                Did::Nothing
            }
            _ => Did::Nothing,
        }
    }
    pub fn go(&mut self, n: Nav, s: &mut Settings, v: &View) -> Did {
        let c = self.count();
        let step = |m: &mut Menu, d: i32| {
            let mut i = m.pick as i32;
            loop {
                i += d;
                if i < 0 || i >= c as i32 {
                    return;
                }
                if m.free(i as usize, v) {
                    m.pick = i as usize;
                    m.taps.push(0);
                    return;
                }
            }
        };
        let grid = self.page == Page::Places;
        match n {
            Nav::Up if grid => {
                if self.pick == 8 {
                    if let Some(i) = (0..8).rev().find(|i| self.free(*i, v)) {
                        self.pick = i;
                        self.taps.push(0);
                    }
                } else if self.pick >= 4 && self.free(self.pick - 4, v) {
                    self.pick -= 4;
                    self.taps.push(0);
                }
            }
            Nav::Down if grid => {
                if self.pick < 8 {
                    self.pick = if self.pick < 4 && self.free(self.pick + 4, v) { self.pick + 4 } else { 8 };
                    self.taps.push(0);
                }
            }
            Nav::Up => step(self, -1),
            Nav::Down => step(self, 1),
            Nav::Left | Nav::Right => {
                let d = if n == Nav::Right { 1 } else { -1 };
                match self.page {
                    Page::Settings => self.nudge(self.pick, d, s),
                    Page::Places => step(self, d),
                    Page::Main => {}
                }
            }
            Nav::Ok => return self.choose(s, v),
            Nav::Back | Nav::Menu => return self.back(),
        }
        Did::Nothing
    }
    fn under(&self, p: Vec2, v: &View) -> Option<usize> {
        (0..self.count()).find(|i| {
            let (c, h) = self.spot(*i, v);
            let d = (p - c).abs();
            d.x <= h.x && d.y <= h.y && self.free(*i, v)
        })
    }
    /// The pointer has moved, or is somewhere while the page changes.
    pub fn point(&mut self, at: (i32, i32), s: &mut Settings, v: &View) {
        if at == self.last {
            return;
        }
        let first = self.last.0 < 0;
        self.last = at;
        if first {
            return;
        }
        let p = Vec2::new(at.0 as f32, at.1 as f32);
        if self.held {
            self.slide(p, s, v);
        } else if let Some(i) = self.under(p, v)
            && i != self.pick
        {
            self.pick = i;
            self.taps.push(0);
        }
    }
    fn slide(&mut self, p: Vec2, s: &mut Settings, v: &View) {
        let (a, l) = self.rail(self.pick, v);
        if let Some(x) = Menu::part(s, self.pick) {
            *x = ((p.x - a.x) / l).clamp(0.0, 1.0);
        }
    }
    pub fn press(&mut self, on: bool, at: (i32, i32), s: &mut Settings, v: &View) -> Did {
        if !on {
            self.held = false;
            return Did::Nothing;
        }
        self.last = at;
        let p = Vec2::new(at.0 as f32, at.1 as f32);
        let Some(i) = self.under(p, v) else { return Did::Nothing };
        self.pick = i;
        if self.page == Page::Settings {
            let (a, l) = self.rail(i, v);
            if Menu::part(s, i).is_some() {
                self.held = true;
                self.slide(p, s, v);
                self.taps.push(0);
                return Did::Nothing;
            }
            // the left half of something with steps goes back, the right half on
            if i == 5 || i == 7 {
                self.nudge(i, if p.x < a.x + l * 0.5 { -1 } else { 1 }, s);
                return Did::Nothing;
            }
        }
        self.choose(s, v)
    }
    pub fn tick(&mut self, dt: f32) {
        self.t += dt;
        self.shown = if self.open { (self.shown + dt / 0.45).min(1.0) } else { (self.shown - dt / 0.30).max(0.0) };
        self.since += dt;
        for (i, w) in self.warm.iter_mut().enumerate() {
            *w = near(*w, (i == self.pick) as u32 as f32, 14.0, dt);
        }
    }
    /// The small light goes where one points.
    fn lead(&mut self, to: Vec2, dt: f32) {
        if self.since < 0.02 && self.shown < 0.1 {
            self.light = (to, Vec2::ZERO);
        }
        let k = 17.0;
        let (p, w) = self.light;
        let a = (to - p) * k * k - w * 2.0 * k;
        let w = w + a * dt.min(0.02);
        self.light = (p + w * dt.min(0.02), w);
    }
    pub fn draw(&mut self, out: &mut Vec<Mark>, s: &Settings, v: &View, dt: f32) {
        if self.shown <= 0.0 {
            return;
        }
        let (u, on) = (v.u(), ease(self.shown));
        let c = Vec2::new(v.w, v.h) * 0.5;
        let size = 17.0 * u;
        // each line writes itself, one after the other
        let written = |i: usize, t: f32| ease_in(0.03 * i as f32, 0.03 * i as f32 + 0.32, t);
        let pen = |w: f32, a: f32, done: f32| Pen { size, thick: (size * 0.05).max(0.6), glow: size * (0.25 + 0.35 * w), col: DIM.lerp(LIT, w).extend(a * on), done };
        let mut to = c;
        match self.page {
            Page::Main => {
                let t = 27.0 * u;
                ink::write(out, "phosphene", Vec2::new(c.x - ink::wide("phosphene") * t * 0.5, c.y - 268.0 * u), Pen { size: t, thick: (t * 0.045).max(0.6), glow: t * 0.4, col: Vec3::new(0.55, 0.50, 0.75).extend(0.9 * on), done: ease_in(0.0, 0.8, self.since) });
                for (i, l) in ["go on", "places", "settings", "leave"].iter().enumerate() {
                    let (p, _) = self.spot(i, v);
                    let w = ink::wide(l) * size;
                    ink::write(out, l, p + Vec2::new(-w * 0.5, size * 0.5), pen(self.warm[i], 1.0, written(i, self.since)));
                    if i == self.pick {
                        to = p + Vec2::new(-w * 0.5 - 36.0 * u, 0.0);
                    }
                }
                let n = 6;
                for i in 0..n {
                    let a = ease_in(0.15, 0.6, self.since) * on;
                    let at = Vec2::new(c.x + (i as f32 - (n - 1) as f32 * 0.5) * 205.0 * u, v.h - 158.0 * u);
                    cell(out, i, v.pad, at, u, 0.55 * a, 0.0);
                }
            }
            Page::Places => {
                for i in 0..8 {
                    let (p, h) = self.spot(i, v);
                    let w = self.warm[i];
                    let a = ease_in(0.02 * i as f32, 0.02 * i as f32 + 0.35, self.since) * on;
                    if !self.free(i, v) {
                        // somewhere one has not been yet: only a breath on the glass
                        out.push(Mark { a: p.to_array(), b: [h.x * 0.16, 1.0], width: 0.6 * u.max(0.8), soft: 1.0, kind: 2.0, more: 0.0, col: DIM.extend(0.35 * a) });
                        continue;
                    }
                    let r = h.x * (0.86 + 0.10 * w + 0.012 * (self.t * 1.3 + i as f32).sin()) * (0.7 + 0.3 * a);
                    let page = [2 * i as u32 + 1, 2 * i as u32].into_iter().find(|k| v.pages >> k & 1 != 0);
                    if let Some(k) = page {
                        let b = 0.55 + 0.45 * w;
                        out.push(Mark { a: [p.x - r, p.y - r], b: [p.x + r, p.y + r], width: 0.0, soft: 1.5, kind: 3.0, more: k as f32, col: Vec3::splat(b).extend(a) });
                    }
                    out.push(Mark { a: p.to_array(), b: [r + 1.0 * u, 1.0], width: (0.8 + 0.7 * w) * u.max(0.8), soft: 1.2 + 5.0 * w * u, kind: 2.0, more: 0.0, col: DIM.lerp(LIT, w).extend(a) });
                    if w > 0.01 {
                        let l = PLACES[i];
                        let z = 12.0 * u;
                        ink::write(out, l, Vec2::new(p.x - ink::wide(l) * z * 0.5, p.y + h.y + 27.0 * u), Pen { size: z, thick: (z * 0.05).max(0.6), glow: z * 0.5, col: LIT.extend(w * a), done: 1.0 });
                    }
                    if i == self.pick {
                        let x = self.t * 1.1;
                        to = p + Vec2::new(x.cos(), x.sin()) * (r + 15.0 * u);
                    }
                }
                self.word(out, 8, "back", v, size, &mut to, pen(self.warm[8], 1.0, written(4, self.since)));
            }
            Page::Settings => {
                const NAMES: [&str; ROWS] = ["mouse", "invert look", "wide view", "sound", "trip", "sharpness", "vsync", "frame limit", "full screen", "back"];
                let size = 14.0 * u;
                for (i, l) in NAMES.iter().enumerate() {
                    let (p, _) = self.spot(i, v);
                    let w = self.warm[i];
                    let a = ease_in(0.02 * i as f32, 0.02 * i as f32 + 0.3, self.since) * on;
                    let q = Pen { size, thick: (size * 0.05).max(0.6), glow: size * (0.2 + 0.35 * w), col: DIM.lerp(LIT, w).extend(on), done: written(i, self.since) };
                    if i == 9 {
                        self.word(out, 9, l, v, size, &mut to, q);
                        continue;
                    }
                    let x = p.x - 40.0 * u - ink::wide(l) * size;
                    ink::write(out, l, Vec2::new(x, p.y + size * 0.5), q);
                    if i == self.pick {
                        to = Vec2::new(x - 30.0 * u, p.y);
                    }
                    let (r, long) = self.rail(i, v);
                    let col = DIM.lerp(LIT, w).extend(a);
                    let line = |a: Vec2, b: Vec2, w: f32, c: Vec4| Mark { a: a.to_array(), b: b.to_array(), width: w, soft: 1.0, kind: 0.0, more: 0.0, col: c };
                    let mut s = *s;
                    if let Some(x) = Menu::part(&mut s, i) {
                        let m = r + Vec2::new(long * *x, 0.0);
                        out.push(line(r, r + Vec2::new(long, 0.0), 0.7 * u.max(0.8), DIM.extend(0.55 * a)));
                        out.push(line(r, m, 1.1 * u.max(0.7), col));
                        out.push(line(m, m + Vec2::new(0.01, 0.0), (5.0 + 2.0 * w) * u, col));
                    } else if let Some(on) = match i { 1 => Some(s.flip), 6 => Some(s.vsync), 8 => Some(s.full), _ => None } {
                        let h = Vec2::new(23.0, 11.5) * u;
                        let m = r + Vec2::new(h.x, 0.0);
                        out.push(Mark { a: (m - h).to_array(), b: (m + h).to_array(), width: 0.8 * u.max(0.8), soft: 1.0, kind: 1.0, more: h.y, col: DIM.lerp(LIT, 0.3 + 0.7 * w).extend(a * if on { 1.0 } else { 0.5 }) });
                        let d = m + Vec2::new(if on { h.x - h.y } else { h.y - h.x }, 0.0);
                        out.push(line(d, d + Vec2::new(0.01, 0.0), 6.0 * u, if on { WARM.extend(a) } else { DIM.extend(a) }));
                    } else {
                        let l = if i == 5 { if s.sharp == 0 { "auto".into() } else { format!("{:.0}%", SHARP[s.sharp as usize] * 100.0) } } else if s.cap == 0 { "none".into() } else { s.cap.to_string() };
                        let (first, last) = if i == 5 { (s.sharp == 0, s.sharp as usize == SHARP.len() - 1) } else { (s.cap == CAPS[0], s.cap == CAPS[CAPS.len() - 1]) };
                        let y = r.y + size * 0.5;
                        let arrow = |c: &str, x: f32, off: bool| (c.to_string(), x, if off { 0.18 } else { 0.35 + 0.65 * w });
                        for (c, x, a2) in [arrow("<", r.x, first), arrow(">", r.x + 150.0 * u, last)] {
                            ink::write(out, &c, Vec2::new(x, y), Pen { size: size * 0.8, thick: (size * 0.05).max(0.6), glow: 0.0, col: col.truncate().extend(a * a2), done: 1.0 });
                        }
                        ink::write(out, &l, Vec2::new(r.x + 78.0 * u - ink::wide(&l) * size * 0.5, y), Pen { size, thick: (size * 0.05).max(0.6), glow: size * 0.3 * w, col, done: 1.0 });
                    }
                }
            }
        }
        // ---- and the light
        self.lead(to, dt);
        let r = (3.4 + 0.6 * (self.t * 5.0).sin()) * u;
        ink::write(out, ".", self.light.0, Pen { size: 1.0, thick: r, glow: 13.0 * u, col: WARM.extend(on), done: 1.0 });
    }
    fn word(&self, out: &mut Vec<Mark>, i: usize, l: &str, v: &View, size: f32, to: &mut Vec2, pen: Pen) {
        let (p, _) = self.spot(i, v);
        let w = ink::wide(l) * size;
        ink::write(out, l, p + Vec2::new(-w * 0.5, size * 0.5), pen);
        if i == self.pick {
            *to = p + Vec2::new(-w * 0.5 - 34.0 * v.u(), 0.0);
        }
    }
}
/// A key: a small box with something in it.
fn cap(out: &mut Vec<Mark>, l: &str, at: Vec2, u: f32, col: Vec4, lit: f32) {
    let size = 9.0 * u;
    let w = (ink::wide(l) * size * 0.5 + 9.0 * u).max(16.5 * u);
    let h = Vec2::new(w, 16.5 * u);
    if lit > 0.01 {
        out.push(Mark { a: (at - h).to_array(), b: (at + h).to_array(), width: 0.0, soft: 1.0, kind: 1.0, more: 6.0 * u, col: col.truncate().extend(col.w * 0.22 * lit) });
    }
    out.push(Mark { a: (at - h).to_array(), b: (at + h).to_array(), width: 0.6 * u.max(0.9), soft: 1.0, kind: 1.0, more: 6.0 * u, col });
    // (what hangs below the line hangs in the middle, too)
    let deep = if l.chars().all(|c| "acemnorsuvwxz".contains(c)) { 0.5 } else { 0.62 };
    ink::write(out, l, at + Vec2::new(-ink::wide(l) * size * 0.5, size * deep), Pen { size, thick: (size * 0.055).max(0.55), glow: 0.0, col, done: 1.0 });
}
/// What is printed on a key, if it is one letter.
fn letter(k: u16, or: &str) -> String {
    let n = key_name(k).to_lowercase();
    if n.len() == 1 && n.chars().all(|c| c.is_ascii_alphanumeric()) { n } else { or.into() }
}
pub const CELLS: [&str; 6] = ["look", "fly", "up and down", "faster", "sing", "other dimension"];
/// One thing one can do: a picture of it, and its name. `beat`: 0..1, it moves a little to show how.
pub fn cell(out: &mut Vec<Mark>, which: usize, pad: bool, at: Vec2, u: f32, a: f32, beat: f32) {
    if a <= 0.004 {
        return;
    }
    let col = Vec3::new(0.80, 0.76, 0.98).extend(a);
    let v = |x: f32, y: f32| at + Vec2::new(x, y) * u;
    let icon = |out: &mut Vec<Mark>, c: &str, at: Vec2| ink::write(out, c, at + Vec2::new(-11.0, 16.0) * u, Pen { size: 22.0 * u, thick: 0.75 * u.max(0.8), glow: 0.0, col, done: 1.0 });
    let sway = (beat * std::f32::consts::TAU).sin();
    let push = (beat * std::f32::consts::TAU).sin().max(0.0);
    match (which, pad) {
        (0, false) => icon(out, "\u{1}", v(sway * 14.0, 0.0)),
        (0, true) => cap(out, "right stick", v(sway * 8.0, 0.0), u, col, 0.0),
        (1, false) => {
            cap(out, &letter(super::hand::W, "w"), v(0.0, -18.5), u, col, push);
            cap(out, &letter(super::hand::A, "a"), v(-37.0, 18.5), u, col, 0.0);
            cap(out, &letter(super::hand::S, "s"), v(0.0, 18.5), u, col, 0.0);
            cap(out, &letter(super::hand::D, "d"), v(37.0, 18.5), u, col, 0.0);
        }
        (1, true) => cap(out, "left stick", v(0.0, -push * 7.0), u, col, 0.0),
        (2, false) => {
            cap(out, "space", v(-34.0, 0.0), u, col, 0.0);
            cap(out, "ctrl", v(38.0, 0.0), u, col, 0.0);
        }
        (2, true) => {
            cap(out, "a", v(-20.0, 0.0), u, col, 0.0);
            cap(out, "b", v(20.0, 0.0), u, col, 0.0);
        }
        (3, _) => cap(out, if pad { "lt" } else { "shift" }, v(0.0, 0.0), u, col, 0.0),
        (4, false) => {
            icon(out, "\u{2}", v(0.0, 0.0));
            if push > 0.0 {
                out.push(Mark { a: v(0.0, 0.0).to_array(), b: [(22.0 + 26.0 * beat.fract()) * u, 1.0], width: 0.6 * u.max(0.9), soft: 1.0, kind: 2.0, more: 0.0, col: col.truncate().extend(a * push * 0.6) });
            }
        }
        (4, true) => cap(out, "rt", v(0.0, 0.0), u, col, push),
        (_, false) => {
            icon(out, "\u{3}", v(-13.0, 0.0));
            let y = sway * 4.0;
            for (c, y) in [("\u{2191}", -4.0 + y), ("\u{2193}", 17.0 + y)] {
                ink::write(out, c, v(13.0, y), Pen { size: 13.0 * u, thick: 0.7 * u.max(0.8), glow: 0.0, col, done: 1.0 });
            }
        }
        (_, true) => {
            cap(out, "lb", v(-20.0, 0.0), u, col, 0.0);
            cap(out, "rb", v(20.0, 0.0), u, col, push);
        }
    }
    let z = 9.5 * u;
    let l = CELLS[which.min(5)];
    ink::write(out, l, v(0.0, 66.0) - Vec2::new(ink::wide(l) * z * 0.5, 0.0), Pen { size: z, thick: (z * 0.055).max(0.55), glow: 0.0, col, done: 1.0 });
}
/// Something one could try, shown for as long as one has not.
#[derive(Default)]
pub struct Hint {
    want: Want,
    shown: f32,
    long: f32,
    t: f32,
}
impl Hint {
    fn bit(w: Want) -> u32 {
        use super::keep::*;
        match w {
            Want::Nothing => 0,
            Want::Look => LOOKED,
            Want::Fly => FLOWN,
            Want::Sing => SUNG,
            Want::Turn => TURNED,
        }
    }
    /// `known`: what one has done before; `did`: what one is doing right now
    pub fn tick(&mut self, want: Want, known: u32, did: u32, dt: f32) {
        self.t += dt;
        // whoever knows it already is only reminded after a while
        self.long = if want == Want::Nothing || did & Hint::bit(want) != 0 { 0.0 } else { self.long + dt };
        let on = want != Want::Nothing && self.long > if known & Hint::bit(want) != 0 { 24.0 } else { 0.4 };
        if on && (self.shown <= 0.0 || self.want == want) {
            self.want = want;
            self.shown = (self.shown + dt / 1.1).min(1.0);
        } else {
            self.shown = (self.shown - dt / 0.6).max(0.0);
        }
    }
    pub fn draw(&self, out: &mut Vec<Mark>, v: &View, much: f32) {
        let which = match self.want {
            Want::Nothing => return,
            Want::Look => 0,
            Want::Fly => 1,
            Want::Sing => 4,
            Want::Turn => 5,
        };
        let u = v.u() * 1.18;
        let a = ease(self.shown) * much;
        // (a little dusk behind it, or nobody could read it in front of all those lines)
        let c = Vec2::new(v.w * 0.5, v.h - 150.0 * v.u());
        for (w, h) in [(150.0, 105.0), (105.0, 78.0)] {
            let h = Vec2::new(w, h) * u;
            out.push(Mark { a: (c - h).to_array(), b: (c + h).to_array(), width: 0.0, soft: 130.0 * u, kind: 1.0, more: h.y, col: Vec3::ZERO.extend(0.46 * a) });
        }
        cell(out, which, v.pad, Vec2::new(v.w * 0.5, v.h - 175.0 * v.u()), u, a, self.t * 0.55);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn view() -> View {
        View { w: 1920.0, h: 1080.0, seen: 0b1011, pages: 1, place: 1, pad: false }
    }
    #[test]
    fn keys_reach_everything() {
        let (mut m, mut s, v) = (Menu::new(), Settings::default(), view());
        m.open();
        assert_eq!(m.go(Nav::Ok, &mut s, &v), Did::Close);
        m.go(Nav::Down, &mut s, &v);
        m.go(Nav::Ok, &mut s, &v);
        assert_eq!((m.page, m.pick), (Page::Places, 1));
        // the third one has not been seen: one goes past it
        m.go(Nav::Right, &mut s, &v);
        assert_eq!(m.pick, 3);
        assert_eq!(m.go(Nav::Ok, &mut s, &v), Did::Go(3));
        m.go(Nav::Down, &mut s, &v);
        assert_eq!(m.pick, 8);
        m.go(Nav::Ok, &mut s, &v);
        assert_eq!((m.page, m.pick), (Page::Main, 1));
        m.go(Nav::Down, &mut s, &v);
        m.go(Nav::Ok, &mut s, &v);
        assert_eq!(m.page, Page::Settings);
        for _ in 0..30 {
            m.go(Nav::Right, &mut s, &v);
        }
        assert_eq!(s.mouse, 1.0);
        for i in 1..ROWS - 1 {
            let was = s;
            m.go(Nav::Down, &mut s, &v);
            assert_eq!(m.pick, i);
            m.go(Nav::Right, &mut s, &v);
            m.go(Nav::Left, &mut s, &v);
            m.go(Nav::Left, &mut s, &v);
            assert!(s != was || i == 5 || i == 7 || i == 1, "{i}");
        }
        assert_eq!(m.go(Nav::Menu, &mut s, &v), Did::Nothing);
        assert_eq!(m.go(Nav::Menu, &mut s, &v), Did::Close);
    }
    #[test]
    fn the_pointer_hits_what_one_sees() {
        let (mut m, mut s, v) = (Menu::new(), Settings::default(), view());
        m.open();
        m.point((5, 5), &mut s, &v);
        let at = |m: &Menu, i: usize| { let p = m.spot(i, &v).0; (p.x as i32, p.y as i32) };
        let p = at(&m, 2);
        m.point(p, &mut s, &v);
        assert_eq!(m.pick, 2);
        m.press(true, p, &mut s, &v);
        assert_eq!(m.page, Page::Settings);
        // a slider: where one presses is where it is, and it follows
        let (a, l) = m.rail(3, &v);
        m.press(true, ((a.x + l * 0.25) as i32, a.y as i32), &mut s, &v);
        assert!((s.loud - 0.25).abs() < 0.01);
        m.point(((a.x + l * 2.0) as i32, 0), &mut s, &v);
        assert_eq!((s.loud, m.pick), (1.0, 3));
        m.press(false, (0, 0), &mut s, &v);
        m.point((a.x as i32, a.y as i32), &mut s, &v);
        assert_eq!(s.loud, 1.0);
        // nothing lies on top of anything else
        for page in [Page::Main, Page::Places, Page::Settings] {
            m.turn_to(page, 0);
            for i in 0..m.count() {
                for k in 0..i {
                    let ((a, b), (c, d)) = (m.spot(i, &v), m.spot(k, &v));
                    let g = (a - c).abs() - b - d;
                    assert!(g.x >= 0.0 || g.y >= 0.0, "{page:?} {i} {k}");
                }
            }
        }
    }
}
