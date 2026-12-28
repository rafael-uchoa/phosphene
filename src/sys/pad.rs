//! A gamepad, if there is one. Asked on a thread of its own: looking for one that is not there can take a millisecond.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::UI::Input::XboxController::*;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Pad {
    pub here: bool,
    pub left: [f32; 2],
    pub right: [f32; 2],
    pub lt: f32,
    pub rt: f32,
    pub buttons: u16,
}
pub const A: u16 = 0x1000;
pub const B: u16 = 0x2000;
pub const START: u16 = 0x10;
pub const BACK: u16 = 0x20;
pub const LB: u16 = 0x100;
pub const RB: u16 = 0x200;
pub const UP: u16 = 1;
pub const DOWN: u16 = 2;
pub const LEFT: u16 = 4;
pub const RIGHT: u16 = 8;

pub struct Pads {
    now: Arc<Mutex<Pad>>,
    quit: Arc<AtomicBool>,
}
/// Sticks never rest exactly in the middle, and the way out of there should begin gently.
fn stick(x: i16, y: i16) -> [f32; 2] {
    let (x, y) = (x as f32 / 32767.0, y as f32 / 32767.0);
    let l = (x * x + y * y).sqrt();
    let k = ((l - 0.18) / 0.8).clamp(0.0, 1.0);
    if l < 1e-4 { [0.0; 2] } else { [x / l * k * k.sqrt(), y / l * k * k.sqrt()] }
}
impl Pads {
    pub fn new() -> Pads {
        let p = Pads { now: Arc::default(), quit: Arc::default() };
        let (now, quit) = (p.now.clone(), p.quit.clone());
        let _ = std::thread::Builder::new().name("pad".into()).spawn(move || {
            let mut who = 0;
            while !quit.load(Relaxed) {
                let mut s = XINPUT_STATE::default();
                let ok = unsafe { XInputGetState(who, &mut s) } == 0;
                let g = s.Gamepad;
                let t = |v: u8| (v as f32 / 255.0 - 0.06).max(0.0) / 0.94;
                let new = if ok { Pad { here: true, left: stick(g.sThumbLX, g.sThumbLY), right: stick(g.sThumbRX, g.sThumbRY), lt: t(g.bLeftTrigger), rt: t(g.bRightTrigger), buttons: g.wButtons.0 } } else { Pad::default() };
                if let Ok(mut n) = now.lock() {
                    *n = new;
                }
                if ok {
                    std::thread::sleep(Duration::from_millis(4));
                } else {
                    who = (who + 1) % 4;
                    std::thread::sleep(Duration::from_millis(700));
                }
            }
        });
        p
    }
    pub fn get(&self) -> Pad {
        self.now.lock().map_or(Pad::default(), |n| *n)
    }
}
impl Drop for Pads {
    fn drop(&mut self) {
        self.quit.store(true, Relaxed);
    }
}
