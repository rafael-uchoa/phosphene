//! What one hears. The game says what happens, a thread of its own makes music of it, and the music says what to move to.
mod desk;
mod dsp;
mod out;
mod scores;
mod space;
mod stage;
mod voice;
mod wave;

pub use desk::{Desk, Heard, Scene};
#[cfg(feature = "lab")]
pub use dsp::RATE;
pub use wave::Waves;

use crate::game::Cue;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// The newest that is known, and everything that has happened since somebody last looked.
#[derive(Default)]
pub struct Letter {
    heard: Option<Heard>,
    cues: Vec<Cue>,
}
/// What the game and the music know of each other.
#[derive(Default)]
pub struct Link {
    letter: Mutex<Letter>,
    env: [AtomicU32; 16],
    beat: AtomicU64,
    quit: AtomicBool,
    /// a number for the output Windows prefers
    want: AtomicU64,
    /// how often there was nothing to play when something was needed, and how much of the time is spent
    pub gaps: AtomicU32,
    pub load: AtomicU32,
}
impl Link {
    fn tell(&self, d: &Desk) {
        for (a, v) in self.env.iter().zip(d.env) {
            a.store(v.to_bits(), Relaxed);
        }
        self.beat.store(d.beat.to_bits(), Relaxed);
    }
    /// Takes what has come in. Never waits: whoever writes the letter right now will be done the next time.
    fn read(&self, d: &mut Desk, spare: &mut Vec<Cue>) {
        if let Ok(mut l) = self.letter.try_lock()
            && let Some(h) = l.heard.take()
        {
            std::mem::swap(&mut l.cues, spare);
            drop(l);
            d.hear(h, spare);
            spare.clear();
        }
    }
}
pub struct Audio {
    pub link: Arc<Link>,
    threads: Vec<JoinHandle<()>>,
}
impl Audio {
    /// Begins at once: the waves are made while the first picture is still dark.
    pub fn new() -> Audio {
        let link = Arc::new(Link::default());
        let (a, b) = (link.clone(), link.clone());
        let spawn = |name: &str, f: Box<dyn FnOnce() + Send>| std::thread::Builder::new().name(name.into()).stack_size(4 << 20).spawn(f).ok();
        let threads = [
            spawn("music", Box::new(move || {
                let waves = Arc::new(Waves::new());
                out::work(a, Desk::new(waves));
            })),
            spawn("ears", Box::new(move || out::watch(b))),
        ];
        Audio { link, threads: threads.into_iter().flatten().collect() }
    }
    pub fn tell(&self, h: Heard, cues: &mut Vec<Cue>) {
        if let Ok(mut l) = self.link.letter.lock() {
            l.heard = Some(h);
            l.cues.append(cues);
            // (nobody listens: then it need not grow for ever either)
            if l.cues.len() > 500 {
                l.cues.clear();
            }
        }
    }
    /// Somebody plays, whether there is anything to hear it with or not.
    pub fn sounds(&self) -> bool {
        self.threads.first().is_some_and(|t| !t.is_finished())
    }
    /// Sixteen lights and the beat.
    pub fn feel(&self) -> ([f32; 16], f32) {
        (std::array::from_fn(|i| f32::from_bits(self.link.env[i].load(Relaxed))), f64::from_bits(self.link.beat.load(Relaxed)) as f32)
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        self.link.quit.store(true, Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}
