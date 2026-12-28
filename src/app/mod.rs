//! The game as a program: a window, a clock, two hands and a menu. Everything else is a journey.
pub mod dawn;
mod hand;
mod keep;
mod menu;
mod pace;
#[cfg(feature = "lab")]
mod rig;

use crate::audio::Audio;
use crate::game::{Cue, Hands, Journey, Trace, Want, ease, ease_in, near, places};
use crate::gfx::ink::{self, Pen};
use crate::gfx::{ALBUM, Band, Gfx, Mark, Mote, Shot, built_in};
use crate::sys::clock::{self, Limiter};
use crate::sys::pad::Pads;
use crate::sys::turns::Turns;
use crate::sys::win::{self, Ev, Win};
use dawn::Dawn;
use glam::{Vec2, Vec3, Vec4};
use hand::*;
use keep::*;
use menu::*;
use pace::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};

pub use keep::home;

/// What the eyes do.
#[derive(Clone, Copy, PartialEq)]
enum Eyes {
    /// still shut: the beginning. Seconds until they open
    Shut(f32),
    Opening,
    Open,
    /// they close, and then something happens that nobody sees
    Closing(Then),
}
#[derive(Clone, Copy, PartialEq)]
enum Then {
    Go(u8),
    /// once more from the beginning
    Again,
    Leave,
}
struct App {
    win: Win,
    gfx: Option<Gfx>,
    j: Journey,
    audio: Option<Audio>,
    pads: Pads,
    input: Input,
    menu: Menu,
    hint: Hint,
    set: Settings,
    /// as they are on the disk
    kept: Settings,
    keeper: Keeper,
    known: u32,
    /// how much of each of these things one has done, until one knows it
    done: [f32; 4],
    seen: u32,
    pages: u32,
    eyes: Eyes,
    lid: f32,
    /// seconds since the beginning; how long the name stands on the closed lids
    t: f32,
    name: f32,
    /// how long everything has been over
    over: f32,
    /// 1: the menu is open, and time nearly stands still
    calm: f32,
    unsaved: f32,
    small: bool,
    stats: bool,
    log: Log,
    finder: Finder,
    /// how many places the graphics card knows by now
    ready: Arc<AtomicU32>,
    #[cfg(feature = "lab")]
    rig: rig::Rig,
}
fn trouble(e: impl std::fmt::Display) -> String {
    format!("Phosphene could not start the graphics.\n\nIt needs Windows 10 or 11 and a graphics card with DirectX 11. A newer driver often helps.\n\n{e}")
}
pub fn run() -> i32 {
    win::sharp();
    win::console();
    std::panic::set_hook(Box::new(|p| {
        win::free();
        let said = format!("{p}\n{}\n", std::backtrace::Backtrace::force_capture());
        eprintln!("{said}");
        let _ = std::fs::create_dir_all(home());
        let _ = std::fs::write(home().join("crash.txt"), said);
    }));
    if (!crate::sys::stage::hidden() || crate::args::flag("--twice")) && win::twice() {
        return 0;
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(play));
    win::free();
    let say = match r {
        Ok(Ok(())) => return 0,
        Ok(Err(e)) => e,
        Err(_) => format!("Something broke that should not have. What it was is written in\n{}", home().join("crash.txt").display()),
    };
    if crate::sys::stage::hidden() { eprintln!("{say}") } else { win::tell(&say) }
    1
}
fn play() -> Result<(), String> {
    let hidden = crate::sys::stage::hidden();
    let set = Settings::load();
    let mut win = Win::new(set.full, hidden).map_err(trouble)?;
    let ready = Arc::new(AtomicU32::new(0));
    win.show(Box::new(Dawn::new(ready.clone())));
    clock::urgent();
    clock::first_in_line();
    // (the sound makes its waves while the picture is still being prepared)
    let audio = (!hidden || crate::args::flag("--sound")).then(Audio::new);
    let p = Progress::load();
    let new = p.place == 0 || p.place as usize >= places::ALL.len();
    let j = if new { Journey::from("grey", Trace::after(p.led.clone()), p.round) } else { Journey::from(places::ALL[p.place as usize], p.trace(), p.round) };
    let mut a = App {
        win,
        gfx: None,
        j,
        audio,
        pads: Pads::new(),
        input: Input::new(),
        menu: Menu::new(),
        hint: Hint::default(),
        set,
        kept: set,
        keeper: Keeper::new(),
        known: p.known,
        done: [0.0; 4],
        seen: p.seen | 1,
        pages: 0,
        eyes: Eyes::Shut(if new { 0.5 } else { 2.9 }),
        lid: 1.0,
        t: 0.0,
        name: if new { 0.0 } else { 3.4 },
        over: 0.0,
        calm: 0.0,
        unsaved: 0.0,
        small: false,
        stats: false,
        log: Log::default(),
        finder: Finder::new(),
        ready,
        #[cfg(feature = "lab")]
        rig: rig::Rig::new(),
    };
    #[cfg(feature = "lab")]
    a.for_tests();
    a.graphics()?;
    if !a.wake() {
        return Ok(());
    }
    let r = a.live();
    a.keep_all();
    a.log.tell();
    #[cfg(feature = "lab")]
    a.after_tests();
    r
}
impl App {
    /// The device and everything on it: at the beginning, and again when the driver has gone away.
    fn graphics(&mut self) -> Result<(), String> {
        self.gfx = None;
        let (w, h) = self.win.size();
        let codes = built_in();
        let mut g = None;
        let mut why = String::new();
        // (a driver that is being replaced comes back after a few seconds)
        for i in 0..14 {
            match Gfx::new(Some(self.win.hwnd), w.max(64), h.max(64), &codes) {
                Ok(n) => {
                    g = Some(n);
                    break;
                }
                Err(e) if i < 13 && self.t > 0.0 => {
                    why = e.to_string();
                    std::thread::sleep(Duration::from_millis(600));
                }
                Err(e) => return Err(trouble(e)),
            }
        }
        let Some(mut g) = g else { return Err(trouble(why)) };
        for k in 0..ALBUM.2 {
            if let Some(d) = load_photo(k) {
                g.set_photo(k, &d);
                self.pages |= 1 << k;
            }
        }
        g.rank(4);
        let (ready, win) = (&self.ready, &self.win);
        rehearse(&mut g, |k| {
            ready.store(k, Relaxed);
            !win.closed()
        })
        .map_err(trouble)?;
        g.scale = self.finder.scale;
        self.gfx = Some(g);
        Ok(())
    }
    /// Everything is ready. It begins when somebody looks: until then the small light goes on breathing. False: nobody wants to.
    fn wake(&mut self) -> bool {
        let mut news = vec![];
        while !self.win.focus {
            if !self.win.pump(&mut news) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(4));
        }
        self.ready.store(dawn::GO, Relaxed);
        let t = Instant::now();
        #[cfg(feature = "lab")]
        {
            println!("everything was ready after {:.2} s", self.rig.began.elapsed().as_secs_f32());
            self.complain("while everything was being prepared");
        }
        while self.win.by_hand() && t.elapsed().as_secs() < 3 {
            std::thread::sleep(Duration::from_millis(2));
        }
        // (whatever the hands have done until now was not meant for anything)
        self.win.pump(&mut news)
    }
    fn view(&self) -> View {
        let (w, h) = self.win.size();
        View { w: w.max(1) as f32, h: h.max(1) as f32, seen: self.seen, pages: self.pages, place: self.j.place(), pad: self.input.with_pad }
    }
    fn live(&mut self) -> Result<(), String> {
        let mut limit = Limiter::new();
        let mut turns = Turns::new(self.win.hwnd);
        let mut steady = Steady::new();
        let mut news = vec![];
        // (the screen says so once for every picture: whoever asks twice waits in vain)
        let mut may = false;
        // a finished picture that waits for the next turn of the screen
        let mut held = false;
        // (where nobody looks there is no screen that would set the pace)
        let alone = crate::sys::stage::hidden() && !crate::sys::stage::grain();
        loop {
            // ---- when the screen can take another picture
            let away = !self.win.focus && self.t > 1.0;
            let cap = if self.small { 30.0 } else if away && !crate::sys::stage::hidden() { 40.0 } else { self.set.cap as f32 };
            let hz = self.win.hertz();
            let even = self.set.vsync && (cap < 1.0 || cap >= hz - 0.5) && !self.small;
            // (where a turn is short, a picture may take one more: nobody feels that, but everybody sees one that is missing)
            let quick = even && hz > 110.0;
            if even {
                // (what fills the screen goes there directly, and best while the screen has a rest between two turns: a driver that makes
                // nobody wait may change pictures at once, and then there would be a seam. A window, however, is picked up by Windows, some
                // time in the first half of a turn. Whatever is handed over just then is seen twice, or not at all: that was measured. And
                // before the next turn there must be time enough)
                turns.wait(&mut limit, if quick && !self.win.full { 0.78 / hz } else { 0.0 }, hz);
            }
            if std::mem::take(&mut held) {
                may = false;
                if !self.show()? {
                    steady = Steady::new();
                    continue;
                }
            }
            if !may && !self.small && let Some(g) = &mut self.gfx {
                g.queue(if quick { 2 } else { 1 });
                g.wait(250);
                may = true;
            }
            // (the screen alone sets the pace, or two clocks would argue)
            if !even || alone && !turns.own() {
                limit.wait(cap);
            }
            let began = Instant::now();
            let (real, dt) = steady.step(began, hz, even);
            if even {
                turns.saw(real, hz);
            }
            // ---- what has happened meanwhile
            news.clear();
            if !self.win.pump(&mut news) {
                return Ok(());
            }
            #[cfg(feature = "lab")]
            self.pretend(&mut news);
            for e in news.drain(..) {
                if e == Ev::Screen {
                    turns.moved();
                }
                self.event(e);
            }
            let nav = self.input.pad(self.pads.get(), dt);
            for n in nav {
                if self.menu.open {
                    self.nav(n);
                } else if n == Nav::Menu {
                    self.stop();
                }
            }
            let over = self.go_on(dt);
            if over {
                return Ok(());
            }
            let (w, h) = self.win.size();
            self.small = w < 8 || h < 8;
            if self.small {
                continue;
            }
            // ---- the picture
            if !self.gfx.as_mut().is_some_and(|g| g.resize(w, h)) {
                self.graphics()?;
                (steady, may) = (Steady::new(), false);
                continue;
            }
            self.draw(dt);
            let cpu = began.elapsed();
            #[cfg(feature = "lab")]
            self.photograph();
            if quick && turns.own() && let Some(g) = &self.gfx {
                g.begin_now();
                held = true;
            } else {
                may = false;
                if !self.show()? {
                    steady = Steady::new();
                    continue;
                }
            }
            let Some(g) = &mut self.gfx else { continue };
            let budget = 1000.0 / if self.set.cap > 0 { (self.set.cap as f32).min(hz) } else { hz };
            self.log.add(self.t, (real, dt), cpu.as_secs_f32() * 1000.0, g.gpu_ms, g.gpu_step, budget, g.scale, self.j.here().id());
            if self.set.sharp > 0 {
                g.scale = SHARP[self.set.sharp as usize];
            } else if let Some(ms) = g.work() {
                g.scale = self.finder.tick(dt, ms, budget);
            }
        }
    }
    /// Hands the finished picture over to the screen. False: the driver had gone away, and everything has been made again.
    fn show(&mut self) -> Result<bool, String> {
        let sync = self.set.vsync && !(self.set.cap > 0 && (self.set.cap as f32) < self.win.hertz() - 0.5);
        let Some(g) = &self.gfx else { return Ok(false) };
        if g.present(sync) {
            return Ok(true);
        }
        eprintln!("the graphics driver went away: {}", g.excuse());
        self.graphics()?;
        Ok(false)
    }
    fn event(&mut self, e: Ev) {
        let v = self.view();
        match e {
            Ev::Turn(x, y) if !self.menu.open => self.input.turn(x, y, &self.set),
            Ev::Key(F3, true) => self.stats = !self.stats,
            Ev::Key(F11, true) | Ev::Full => self.set.full = !self.set.full,
            Ev::Key(F12, true) => {
                if let Some(g) = &mut self.gfx {
                    g.shoot();
                }
            }
            Ev::Key(k, on) => {
                if self.menu.open {
                    if on {
                        if let Some(n) = nav(k) {
                            self.nav(n);
                        } else if (k == win::WHEEL_UP || k == win::WHEEL_DOWN) && matches!(self.eyes, Eyes::Open | Eyes::Opening) {
                            self.nav(if k == win::WHEEL_UP { Nav::Up } else { Nav::Down });
                        }
                    }
                } else if on && k == ESC {
                    self.stop();
                } else {
                    self.input.key(k, on);
                }
            }
            Ev::Point(on) if self.menu.open => {
                let d = self.menu.press(on, self.win.pointer(), &mut self.set, &v);
                self.did(d);
            }
            Ev::Focus(false) => {
                self.input.free();
                if self.t > 0.5 {
                    self.stop();
                }
            }
            _ => {}
        }
    }
    fn stop(&mut self) {
        if !matches!(self.eyes, Eyes::Closing(_)) {
            self.input.free();
            self.menu.open();
        }
    }
    fn nav(&mut self, n: Nav) {
        let v = self.view();
        let d = self.menu.go(n, &mut self.set, &v);
        self.did(d);
    }
    fn did(&mut self, d: Did) {
        match d {
            Did::Nothing => {}
            Did::Close => self.menu.open = false,
            Did::Go(p) => {
                self.menu.open = false;
                self.eyes = Eyes::Closing(Then::Go(p));
            }
            Did::Leave => {
                self.menu.open = false;
                self.eyes = Eyes::Closing(Then::Leave);
            }
        }
    }
    /// One step on. True: it is over.
    fn go_on(&mut self, dt: f32) -> bool {
        self.t += dt;
        let v = self.view();
        if self.menu.open {
            self.menu.point(self.win.pointer(), &mut self.set, &v);
        }
        self.menu.tick(dt);
        self.win.grab(!self.menu.open);
        self.win.fill(self.set.full);
        if self.set != self.kept && !self.menu.open {
            self.kept = self.set;
            self.keeper.keep(Task::Settings(self.set));
        }
        // ---- the eyes
        let mut again = None;
        match &mut self.eyes {
            Eyes::Shut(t) => {
                *t -= dt;
                if *t < 0.0 {
                    self.eyes = Eyes::Opening;
                }
            }
            Eyes::Opening => {
                self.lid = (self.lid - dt / 1.7).max(0.0);
                if self.lid <= 0.0 {
                    self.eyes = Eyes::Open;
                }
            }
            Eyes::Open => {}
            Eyes::Closing(then) => {
                self.lid = (self.lid + dt / if *then == Then::Leave { 0.9 } else { 0.6 }).min(1.0);
                if self.lid >= 1.0 {
                    again = Some(*then);
                }
            }
        }
        match again {
            Some(Then::Leave) => return true,
            Some(Then::Go(p)) => {
                self.keep_progress();
                self.begin(places::ALL[p as usize], self.j.round, false);
            }
            Some(Then::Again) => self.begin("grey", self.j.round + 1, true),
            None => {}
        }
        // ---- time nearly stands still while one looks at the menu
        self.calm = near(self.calm, self.menu.open as u32 as f32, 7.0, dt);
        let hands = if self.menu.open || self.lid > 0.6 { Hands::default() } else { self.input.hands(dt, &self.set) };
        #[cfg(feature = "lab")]
        let hands = self.acted(hands, dt);
        let mut did = 0;
        for (k, much) in [hands.turn[0].abs() + hands.turn[1].abs(), if hands.wish != Vec3::ZERO { dt } else { 0.0 }, if hands.sing { dt } else { 0.0 }, hands.notch.abs() * 0.3 + hands.push.abs() * dt].into_iter().enumerate() {
            did |= ((much > 0.0) as u32) << k;
            self.done[k] += much;
            if self.done[k] > [0.7, 0.8, 0.25, 0.8][k] {
                self.known |= 1 << k;
            }
        }
        (self.j.trip, self.j.lens) = (self.set.trip, (0.72 * 1.9f32.powf(self.set.wide - 0.5), 0.35));
        (self.j.lids, self.j.dim) = (ease(self.lid), ease(self.menu.shown));
        let slow = 1.0 - 0.90 * ease(self.calm);
        if let Some(g) = &mut self.gfx {
            self.j.hear(g.me());
        }
        let (env, beat) = self.feel();
        self.j.tick(dt * slow, hands, &env, beat);
        for k in std::mem::take(&mut self.menu.taps) {
            self.j.cues.push(Cue::Tap(k));
        }
        let mut heard = self.j.heard();
        heard.pause = ease(self.calm).max(if self.win.focus || self.t < 2.0 || crate::sys::stage::hidden() { 0.0 } else { 1.0 });
        heard.lids = heard.lids.max(self.j.lids);
        // (louder in steps of the ear)
        heard.loud = 1.25 * self.set.loud * self.set.loud * if self.eyes == Eyes::Closing(Then::Leave) { 1.0 - self.lid } else { 1.0 };
        if crate::sys::stage::hidden() {
            heard.loud = 0.0;
        }
        if let Some(a) = &self.audio {
            a.tell(heard, &mut self.j.cues);
        }
        self.j.cues.clear();
        // ---- what will still be there the next time
        let p = self.j.place();
        if p < 8 && self.seen >> p & 1 == 0 {
            self.seen |= 1 << p;
        }
        self.unsaved += dt;
        if std::mem::take(&mut self.j.changed) || self.unsaved > 60.0 {
            self.keep_progress();
        }
        // ---- after the end comes the beginning
        self.over = if self.j.here().over() >= 1.0 { self.over + dt } else { 0.0 };
        if self.over > 3.0 {
            self.lid = 1.0;
            self.eyes = Eyes::Closing(Then::Again);
        }
        self.hint.tick(if self.menu.open || self.lid > 0.0 { Want::Nothing } else { self.j.here().wants() }, self.known, did, dt);
        false
    }
    fn feel(&self) -> ([f32; 16], f32) {
        match &self.audio {
            Some(a) if a.sounds() => a.feel(),
            // nobody plays: then the places move to a music one only sees
            _ => {
                let beat = self.t * 1.2;
                (std::array::from_fn(|i| (-(beat * (0.5 + i as f32 * 0.25) + i as f32 * 0.37).fract() * 3.0).exp() * 0.7), beat)
            }
        }
    }
    /// Somewhere else, with one's eyes shut.
    fn begin(&mut self, place: &str, round: u32, new: bool) {
        let mut trace = std::mem::take(&mut self.j.trace);
        if new {
            // what one has just done is what the next one will follow
            let led = if trace.leads.is_empty() { trace.led } else { trace.leads };
            trace = Trace::after(led);
        }
        let guide = self.j.guide.hue;
        self.j = Journey::from(place, trace, round);
        self.j.guide.hue = guide;
        if new {
            self.j.guide.hue = 0.16;
        }
        self.over = 0.0;
        self.lid = 1.0;
        self.eyes = Eyes::Shut(if new { 1.2 } else { 0.15 });
    }
    fn draw(&mut self, dt: f32) {
        let v = self.view();
        let mut m = std::mem::take(&mut self.j.marks);
        m.clear();
        // ---- the name, on the inside of the lids
        if self.t < self.name + 1.0 && self.name > 0.0 {
            let u = (v.h / 1080.0).min(v.w / 1500.0);
            let size = 40.0 * u;
            let a = (1.0 - ease_in(self.name - 0.8, self.name + 0.2, self.t)) * (1.0 - ease(self.menu.shown));
            ink::write(&mut m, "phosphene", Vec2::new(v.w * 0.5 - ink::wide("phosphene") * size * 0.5, v.h * 0.5 + size * 0.5), Pen { size, thick: (size * 0.045).max(0.7), glow: size * 0.45, col: Vec3::new(0.80, 0.70, 1.0).extend(a), done: ease_in(0.2, 1.7, self.t) });
        }
        self.hint.draw(&mut m, &v, 1.0 - ease(self.menu.shown));
        self.menu.draw(&mut m, &self.set, &v, dt);
        if self.stats
            && let Some(g) = &self.gfx
        {
            let l = format!("{:.0} / {:.1} / {:.0}%", self.log.rate(), g.gpu_ms, g.scale * 100.0);
            ink::write(&mut m, &l, Vec2::new(22.0, 34.0), Pen { size: 11.0, thick: 0.6, glow: 0.0, col: Vec4::new(0.8, 0.8, 0.9, 1.0), done: 1.0 });
        }
        self.j.marks = m;
        let (env, beat) = self.feel();
        let Some(g) = &mut self.gfx else { return };
        self.j.shot(&env, beat, |s| g.draw(s));
        // ---- a page of the album
        if let Some(p) = self.j.snap.filter(|_| self.lid <= 0.0) {
            g.remember(p);
            g.fetch(p);
            self.pages |= 1 << p;
        }
        if let Some((slot, d)) = g.fetched() {
            self.keeper.keep(Task::Photo(slot, d));
        }
        if let Some((w, h, d)) = g.shot() {
            self.keeper.keep(Task::Picture(w, h, d));
        }
    }
    fn keep_progress(&mut self) {
        self.unsaved = 0.0;
        let t = &self.j.trace;
        let place = self.j.place();
        // (whoever leaves in the last moments goes on where the line begins)
        let p = Progress { place: place.min(8), round: self.j.round, known: self.known, seen: self.seen, way: t.way.clone(), photos: t.photos.clone(), first: t.first.clone(), led: t.led.clone() };
        self.keeper.keep(Task::Progress(Box::new(p)));
    }
    fn keep_all(&mut self) {
        self.keep_progress();
        self.keeper.keep(Task::Settings(self.set));
    }
}
/// Every place once, as it is seen and as it is seen through an opening. `on` hears how many are done and says whether to go on.
pub fn rehearse(g: &mut Gfx, on: impl Fn(u32) -> bool) -> windows::core::Result<()> {
    g.rehearse(|g| {
        let env = [0.0; 16];
        // (one of everything that is not there yet in a place that has only just begun)
        let motes = [0.0, 1.0, 2.0].map(|kind| Mote { at: Vec3::Z, size: 0.5, col: Vec3::ONE, kind, ..Default::default() });
        let marks = [0.0, 1.0, 2.0, 3.0, 4.0].map(|kind| Mark { a: [9.0, 9.0], b: [40.0, 30.0], width: 2.0, soft: 1.0, kind, more: 0.0, col: Vec4::ONE });
        let line = [0.0, 1.0, 2.0, 3.0].map(|x| Vec4::new(x, 0.0, 2.0, 1.0));
        let bands = [Band { first: 0, n: 4, width: 0.1, bright: 1.0, ..Default::default() }];
        for (i, name) in places::ALL.iter().enumerate() {
            let mut a = Journey::new(name);
            a.tick(1.0 / 60.0, Hands::default(), &env, 0.0);
            let mut b = Journey::new(places::ALL[(i + 1) % places::ALL.len()]);
            b.tick(1.0 / 60.0, Hands::default(), &env, 0.0);
            a.shot(&env, 0.0, |s: &Shot| {
                g.draw(s);
                // (the same once more, with the next one behind it)
                b.shot(&env, 0.0, |o: &Shot| {
                    let main = crate::gfx::Place { name: s.main.name, frame: s.main.frame, field: s.main.field };
                    let other = crate::gfx::Place { name: o.main.name, frame: o.main.frame, field: false };
                    g.draw(&Shot { main, other: Some(other), step: s.step, eye: s.eye, motes: &motes, line: Some(&line), bands: &bands, marks: &marks, cut: true });
                });
            });
            if i == 0 {
                g.remember(0);
            }
            g.finish();
            if !on(i as u32 + 1) {
                break;
            }
        }
    })
}
