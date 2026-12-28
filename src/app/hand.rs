//! From whatever one holds to what one wants: mouse, keyboard and gamepad become `Hands`, or steps in the menu.
use super::keep::Settings;
use crate::game::Hands;
use crate::sys::pad::{self, Pad};
use crate::sys::win::{KEYS, LEFT, WHEEL_DOWN, WHEEL_UP};
use glam::Vec3;

// scan codes: places on the keyboard, whatever is printed there
pub const ESC: u16 = 0x01;
pub const W: u16 = 0x11;
pub const A: u16 = 0x1E;
pub const S: u16 = 0x1F;
pub const D: u16 = 0x20;
pub const Q: u16 = 0x10;
pub const E: u16 = 0x12;
const F: u16 = 0x21;
const C: u16 = 0x2E;
const SPACE: u16 = 0x39;
const CTRL: [u16; 2] = [0x1D, 0x11D];
const SHIFT: [u16; 2] = [0x2A, 0x36];
const ENTER: [u16; 2] = [0x1C, 0x11C];
const BACKSPACE: u16 = 0x0E;
const ARROWS: [u16; 4] = [0x148, 0x150, 0x14B, 0x14D];
pub const F3: u16 = 0x3D;
pub const F11: u16 = 0x57;
pub const F12: u16 = 0x58;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nav {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
    /// opens the menu, or closes it
    Menu,
}
/// What a key means while the menu is open.
pub fn nav(k: u16) -> Option<Nav> {
    Some(match k {
        ESC => Nav::Menu,
        BACKSPACE | Q => Nav::Back,
        SPACE => Nav::Ok,
        _ if ENTER.contains(&k) => Nav::Ok,
        _ if k == W || k == ARROWS[0] => Nav::Up,
        _ if k == S || k == ARROWS[1] => Nav::Down,
        _ if k == A || k == ARROWS[2] => Nav::Left,
        _ if k == D || k == ARROWS[3] => Nav::Right,
        _ => return None,
    })
}
pub struct Input {
    down: [bool; KEYS],
    /// how far the view still has to turn, in radians
    owed: [f32; 2],
    notch: f32,
    pad: Pad,
    was: u16,
    stick: [f32; 2],
    held: Option<Nav>,
    again: f32,
    /// the last thing that moved was a gamepad
    pub with_pad: bool,
}
impl Input {
    pub fn new() -> Input {
        Input { down: [false; KEYS], owed: [0.0; 2], notch: 0.0, pad: Pad::default(), was: 0, stick: [0.0; 2], held: None, again: 0.0, with_pad: false }
    }
    /// Lets go of everything: the menu opens, or the window is not in front any more.
    pub fn free(&mut self) {
        self.down = [false; KEYS];
        self.owed = [0.0; 2];
        self.notch = 0.0;
        self.stick = [0.0; 2];
    }
    pub fn key(&mut self, k: u16, on: bool) {
        self.with_pad = false;
        match k {
            WHEEL_UP => self.notch += on as u32 as f32,
            WHEEL_DOWN => self.notch -= on as u32 as f32,
            _ => {
                if let Some(d) = self.down.get_mut(k as usize) {
                    *d = on;
                }
            }
        }
    }
    pub fn turn(&mut self, x: i32, y: i32, s: &Settings) {
        self.with_pad = false;
        let k = 0.0011 * 25f32.powf(s.mouse - 0.5);
        self.owed[0] += x as f32 * k;
        self.owed[1] -= y as f32 * k * if s.flip { -1.0 } else { 1.0 };
    }
    /// Looks at the gamepad. Says what its buttons mean for a menu.
    pub fn pad(&mut self, p: Pad, dt: f32) -> Vec<Nav> {
        let mut o = vec![];
        let new = p.buttons & !self.was;
        self.was = p.buttons;
        self.pad = p;
        if p.buttons != 0 || p.left != [0.0; 2] || p.right != [0.0; 2] || p.lt > 0.1 || p.rt > 0.1 {
            self.with_pad = true;
        }
        for (b, n) in [(pad::START, Nav::Menu), (pad::BACK, Nav::Menu), (pad::A, Nav::Ok), (pad::B, Nav::Back)] {
            if new & b != 0 {
                o.push(n);
            }
        }
        // the cross and the stick: once at once, and again and again if one holds on
        let to = |b: u16, on: bool| p.buttons & b != 0 || on;
        let now = if to(pad::UP, p.left[1] > 0.6) {
            Some(Nav::Up)
        } else if to(pad::DOWN, p.left[1] < -0.6) {
            Some(Nav::Down)
        } else if to(pad::LEFT, p.left[0] < -0.6) {
            Some(Nav::Left)
        } else if to(pad::RIGHT, p.left[0] > 0.6) {
            Some(Nav::Right)
        } else {
            None
        };
        self.again -= dt;
        if now != self.held {
            self.held = now;
            self.again = 0.38;
            o.extend(now);
        } else if now.is_some() && self.again < 0.0 {
            self.again = 0.09;
            o.extend(now);
        }
        o
    }
    pub fn hands(&mut self, dt: f32, s: &Settings) -> Hands {
        let on = |k: u16| self.down[k as usize] as u32 as f32;
        let any = |l: &[u16]| l.iter().any(|k| self.down[*k as usize]);
        let p = self.pad;
        let is = |b: u16| (p.buttons & b != 0) as u32 as f32;
        let mut wish = Vec3::new(on(D) - on(A), any(&[SPACE]) as u32 as f32 - any(&[CTRL[0], CTRL[1], C]) as u32 as f32, on(W) - on(S));
        wish += Vec3::new(on(ARROWS[3]) - on(ARROWS[2]), 0.0, on(ARROWS[0]) - on(ARROWS[1]));
        wish += Vec3::new(p.left[0], is(pad::A) - is(pad::B), p.left[1]);
        let wish = wish.clamp_length_max(1.0);
        // ---- the view: what the mouse did is handed out over a hundredth of a second. Nobody feels it, and every picture turns evenly
        let give = 1.0 - (-dt / 0.011).exp();
        let mut turn = [self.owed[0] * give, self.owed[1] * give];
        self.owed = [self.owed[0] - turn[0], self.owed[1] - turn[1]];
        for o in &mut self.owed {
            if o.abs() < 1e-6 {
                *o = 0.0;
            }
        }
        // (the stick has some weight)
        let k = 1.0 - (-dt / 0.06).exp();
        let rate = 2.6 * 6f32.powf(s.mouse - 0.5);
        for i in 0..2 {
            self.stick[i] += (p.right[i] - self.stick[i]) * k;
            if self.stick[i].abs() < 1e-4 {
                self.stick[i] = 0.0;
            }
        }
        turn[0] += self.stick[0] * rate * dt;
        turn[1] += self.stick[1] * rate * 0.72 * dt * if s.flip { -1.0 } else { 1.0 };
        Hands {
            turn,
            wish,
            fast: any(&SHIFT) || p.lt > 0.4,
            sing: any(&[LEFT, F]) || p.rt > 0.3,
            notch: std::mem::take(&mut self.notch),
            push: on(E) - on(Q) + is(pad::RB) - is(pad::LB),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mouse_is_handed_out_completely() {
        let (mut i, s) = (Input::new(), Settings::default());
        i.turn(1000, -200, &s);
        let mut t = [0.0; 2];
        for _ in 0..240 {
            let h = i.hands(1.0 / 240.0, &s);
            t = [t[0] + h.turn[0], t[1] + h.turn[1]];
        }
        assert!((t[0] - 1.1).abs() < 1e-3 && (t[1] - 0.22).abs() < 1e-3, "{t:?}");
        // and then the hands are still
        assert!(i.hands(0.004, &s).idle());
    }
    #[test]
    fn keys_and_pad() {
        let (mut i, s) = (Input::new(), Settings::default());
        i.key(W, true);
        i.key(D, true);
        i.key(WHEEL_UP, true);
        i.key(WHEEL_UP, false);
        let h = i.hands(0.004, &s);
        assert!((h.wish.length() - 1.0).abs() < 1e-5 && h.wish.x > 0.7 && h.notch == 1.0 && !h.sing);
        i.free();
        assert!(i.hands(0.004, &s).idle());
        let p = Pad { here: true, buttons: pad::DOWN | pad::A, rt: 1.0, ..Default::default() };
        assert_eq!(i.pad(p, 0.004), [Nav::Ok, Nav::Down]);
        assert!(i.pad(p, 0.004).is_empty() && i.with_pad);
        assert_eq!(i.pad(p, 0.5), [Nav::Down]);
        assert!(i.hands(0.004, &s).sing);
    }
}
