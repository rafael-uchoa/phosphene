//! What is still there the next time: how one likes it, how far one has come, what one has seen. Lives in %APPDATA%\Phosphene.
use crate::game::{Trace, trace::First, trace::Spot};
use glam::{Quat, Vec3};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

/// `--home folder`: for tests, which must not touch what belongs to somebody.
pub fn home() -> PathBuf {
    if let Some(p) = crate::args::arg("--home") {
        return p.into();
    }
    std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("Phosphene")
}
/// First under another name: whatever happens, there is always a whole file.
fn write(p: &Path, d: &[u8]) -> std::io::Result<()> {
    if let Some(f) = p.parent() {
        std::fs::create_dir_all(f)?;
    }
    let tmp = p.with_extension("new");
    std::fs::write(&tmp, d)?;
    std::fs::rename(&tmp, p)
}

// ---- how one likes it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// 0..1, the middle is what most people like
    pub mouse: f32,
    pub flip: bool,
    pub wide: f32,
    pub loud: f32,
    pub trip: f32,
    /// 0 as much as this computer can do, otherwise the share of the pixels, in steps
    pub sharp: u8,
    pub vsync: bool,
    /// pictures per second at most; 0: as many as there are
    pub cap: u32,
    pub full: bool,
}
impl Default for Settings {
    fn default() -> Settings {
        Settings { mouse: 0.5, flip: false, wide: 0.5, loud: 0.8, trip: 0.6, sharp: 0, vsync: true, cap: 0, full: true }
    }
}
pub const SHARP: [f32; 5] = [0.0, 0.5, 0.67, 0.83, 1.0];
pub const CAPS: [u32; 7] = [0, 60, 90, 120, 144, 165, 240];
impl Settings {
    pub fn to_text(self) -> String {
        format!("mouse {}\nflip {}\nwide {}\nloud {}\ntrip {}\nsharp {}\nvsync {}\ncap {}\nfull {}\n", self.mouse, self.flip as u8, self.wide, self.loud, self.trip, self.sharp, self.vsync as u8, self.cap, self.full as u8)
    }
    /// Whatever is missing or makes no sense stays as it is by default.
    pub fn from_text(t: &str) -> Settings {
        let d = Settings::default();
        let get = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(k)?.strip_prefix(' ')?.trim().parse::<f32>().ok()).filter(|v| v.is_finite());
        let part = |k: &str, or: f32| get(k).map_or(or, |v| v.clamp(0.0, 1.0));
        let on = |k: &str, or: bool| get(k).map_or(or, |v| v > 0.5);
        Settings {
            mouse: part("mouse", d.mouse),
            flip: on("flip", d.flip),
            wide: part("wide", d.wide),
            loud: part("loud", d.loud),
            trip: part("trip", d.trip),
            sharp: get("sharp").map_or(d.sharp, |v| (v.max(0.0) as usize).min(SHARP.len() - 1) as u8),
            vsync: on("vsync", d.vsync),
            cap: get("cap").map_or(d.cap, |v| if v < 1.0 { 0 } else { v.clamp(30.0, 1000.0) as u32 }),
            full: on("full", d.full),
        }
    }
    pub fn load() -> Settings {
        std::fs::read_to_string(home().join("settings.txt")).map_or_else(|_| Settings::default(), |t| Settings::from_text(&t))
    }
}

// ---- how far one has come
/// One bit for everything one has done at least once.
pub const LOOKED: u32 = 1;
pub const FLOWN: u32 = 2;
pub const SUNG: u32 = 4;
pub const TURNED: u32 = 8;
#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub place: u8,
    pub round: u32,
    pub known: u32,
    /// one bit for every place one has been to
    pub seen: u32,
    pub way: Vec<Spot>,
    pub photos: Vec<(usize, u32)>,
    pub first: Vec<First>,
    /// the way one went ahead of somebody, the last time round
    pub led: Vec<First>,
}
const MAGIC: u32 = 0x5048_4F32;
struct Out(Vec<u8>);
impl Out {
    fn n(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes());
    }
    fn f(&mut self, l: &[f32]) {
        l.iter().for_each(|v| self.0.extend(v.to_le_bytes()));
    }
}
struct In<'a>(&'a [u8]);
impl In<'_> {
    fn n(&mut self) -> Option<u32> {
        let (a, b) = self.0.split_first_chunk::<4>()?;
        self.0 = b;
        Some(u32::from_le_bytes(*a))
    }
    fn f(&mut self) -> Option<f32> {
        self.n().map(f32::from_bits).filter(|v| v.is_finite())
    }
    fn v(&mut self) -> Option<Vec3> {
        Some(Vec3::new(self.f()?, self.f()?, self.f()?))
    }
    /// So many of something, and never more than could be in there.
    fn many<T>(&mut self, size: usize, one: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let n = self.n()? as usize;
        if n * size > self.0.len() {
            return None;
        }
        (0..n).map(|_| one(self)).collect()
    }
}
fn put_first(o: &mut Out, l: &[First]) {
    o.n(l.len() as u32);
    for f in l {
        o.f(&[f.t, f.at.x, f.at.y, f.at.z]);
        o.f(&f.turn.to_array());
        o.n(f.sung.map_or(u32::MAX, |s| (s + 100) as u32));
    }
}
fn get_first(i: &mut In) -> Option<Vec<First>> {
    i.many(36, |i| {
        let (t, at) = (i.f()?, i.v()?);
        let turn = Quat::from_xyzw(i.f()?, i.f()?, i.f()?, i.f()?);
        let s = i.n()?;
        Some(First { t, at, turn, sung: (s < 200).then_some(s as i32 - 100) })
    })
}
fn sum(d: &[u8]) -> u32 {
    d.iter().fold(0x811C_9DC5, |h, b| (h ^ *b as u32).wrapping_mul(0x0100_0193))
}
impl Progress {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut o = Out(vec![]);
        for v in [self.place as u32, self.round, self.known, self.seen] {
            o.n(v);
        }
        o.n(self.way.len() as u32);
        for s in &self.way {
            o.f(&[s.me.x, s.me.y, s.me.z, s.guide.x, s.guide.y, s.guide.z]);
            o.n(s.place as u32);
            o.n((s.sung + 100) as u32);
        }
        o.n(self.photos.len() as u32);
        for (a, b) in &self.photos {
            o.n(*a as u32);
            o.n(*b);
        }
        put_first(&mut o, &self.first);
        put_first(&mut o, &self.led);
        let mut all = Out(vec![]);
        all.n(MAGIC);
        all.n(sum(&o.0));
        all.0.extend(o.0);
        all.0
    }
    pub fn from_bytes(d: &[u8]) -> Option<Progress> {
        let mut i = In(d);
        if i.n()? != MAGIC || i.n()? != sum(i.0) {
            return None;
        }
        let i = &mut i;
        Some(Progress {
            place: i.n()?.min(9) as u8,
            round: i.n()?,
            known: i.n()?,
            seen: i.n()?,
            way: i.many(32, |i| Some(Spot { me: i.v()?, guide: i.v()?, place: i.n()?.min(9) as u8, sung: i.n()?.min(200) as i32 - 100 }))?,
            photos: i.many(8, |i| Some((i.n()? as usize, i.n()?)))?,
            first: get_first(i)?,
            led: get_first(i)?,
        })
    }
    pub fn load() -> Progress {
        std::fs::read(home().join("way.bin")).ok().and_then(|d| Progress::from_bytes(&d)).unwrap_or_default()
    }
    pub fn trace(&self) -> Trace {
        Trace::again(self.way.clone(), self.photos.clone(), self.first.clone(), self.led.clone())
    }
}
/// A photograph as it lies in the album: how large it is, then its colours, packed.
pub fn load_photo(slot: u32) -> Option<Vec<u8>> {
    let (w, h, _) = crate::gfx::ALBUM;
    let d = std::fs::read(home().join(format!("album/{slot:02}.bin"))).ok()?;
    let rgb = miniz_oxide::inflate::decompress_to_vec_with_limit(&d, (w * h * 3) as usize).ok()?;
    (rgb.len() == (w * h * 3) as usize).then(|| rgb.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect())
}

/// Something that has to get onto the disk.
pub enum Task {
    Settings(Settings),
    Progress(Box<Progress>),
    /// which page, red, green, blue and nothing
    Photo(u32, Vec<u8>),
    /// width, height: a picture somebody wanted to have
    Picture(u32, u32, Vec<u8>),
}
/// Writes on a thread of its own: a disk that has to wake up first must not hold a picture back.
pub struct Keeper {
    list: Option<Sender<Task>>,
    thread: Option<JoinHandle<()>>,
}
impl Keeper {
    pub fn new() -> Keeper {
        let (list, tasks) = channel();
        let thread = std::thread::Builder::new().name("keeper".into()).spawn(move || work(tasks)).ok();
        Keeper { list: Some(list), thread }
    }
    pub fn keep(&self, t: Task) {
        if let Some(l) = &self.list {
            let _ = l.send(t);
        }
    }
}
impl Drop for Keeper {
    /// Waits until everything is written.
    fn drop(&mut self) {
        self.list = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
fn work(tasks: Receiver<Task>) {
    crate::sys::clock::quiet();
    for t in tasks {
        let r = match t {
            Task::Settings(s) => write(&home().join("settings.txt"), s.to_text().as_bytes()),
            Task::Progress(p) => write(&home().join("way.bin"), &p.to_bytes()),
            Task::Photo(slot, d) => {
                let rgb: Vec<u8> = d.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
                write(&home().join(format!("album/{slot:02}.bin")), &miniz_oxide::deflate::compress_to_vec(&rgb, 4))
            }
            Task::Picture(w, h, d) => picture(w, h, d),
        };
        if let Err(e) = r {
            eprintln!("could not write: {e}");
        }
    }
}
/// Into the folder where people look for pictures.
fn picture(w: u32, h: u32, mut d: Vec<u8>) -> std::io::Result<()> {
    d.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    let dir = if crate::args::flag("--home") { home() } else { std::env::var_os("USERPROFILE").map_or_else(home, |p| PathBuf::from(p).join("Pictures")).join("Phosphene") };
    std::fs::create_dir_all(&dir)?;
    let free = (1..10_000).map(|i| dir.join(format!("phosphene {i:03}.png"))).find(|p| !p.exists());
    crate::gfx::png(&free.unwrap_or_else(|| dir.join("phosphene.png")).to_string_lossy(), w, h, &d)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_there_and_back() {
        let s = Settings { mouse: 0.25, flip: true, wide: 0.75, loud: 0.0, trip: 1.0, sharp: 3, vsync: false, cap: 144, full: false };
        assert_eq!(Settings::from_text(&s.to_text()), s);
        assert_eq!(Settings::from_text(""), Settings::default());
        let odd = Settings::from_text("mouse 9\nsharp 99\ncap -4\nloud nan\nwide\nfull yes\ngarbage");
        assert_eq!(odd, Settings { mouse: 1.0, sharp: 4, cap: 0, ..Default::default() });
    }
    #[test]
    fn progress_there_and_back() {
        let f = |t: f32, sung| First { t, at: Vec3::new(t, 1.0, -2.0), turn: Quat::from_rotation_y(t), sung };
        let p = Progress { place: 6, round: 3, known: 5, seen: 0xFF, way: vec![Spot { me: Vec3::X, guide: Vec3::Y, place: 2, sung: -99 }, Spot { me: Vec3::Z, guide: Vec3::ONE, place: 3, sung: 7 }], photos: vec![(1, 5)], first: vec![f(0.0, None), f(0.2, Some(-3))], led: vec![f(9.0, Some(4))] };
        let d = p.to_bytes();
        let q = Progress::from_bytes(&d).unwrap();
        assert_eq!((q.place, q.round, q.known, q.seen, q.way.len(), q.photos, q.way[1].sung, q.way[0].sung), (6, 3, 5, 0xFF, 2, vec![(1, 5)], 7, -99));
        assert_eq!((q.first[1].sung, q.first[0].sung, q.led[0].sung, q.led[0].at), (Some(-3), None, Some(4), Vec3::new(9.0, 1.0, -2.0)));
        // half a file, or one with a spot on it: as if there was none
        for cut in [0, 3, 8, 20, d.len() - 1] {
            assert!(Progress::from_bytes(&d[..cut]).is_none());
        }
        let mut bad = d.clone();
        bad[60] ^= 4;
        assert!(Progress::from_bytes(&bad).is_none());
    }
}
