//! For tests: the real game, played by a script. It only makes sense on the hidden desktop, see `sys/stage.rs`.
use super::*;
use crate::args::{arg, flag, num};
use crate::lab::{Actor, sheet};

pub struct Rig {
    actor: Option<Actor>,
    keys: Vec<(f32, String)>,
    up: Vec<u16>,
    pics: Vec<f32>,
    all: Vec<Vec<u8>>,
    size: (u32, u32),
    sec: f32,
    /// `--grain`: which picture was on the screen at which of its turns
    shown: Option<Vec<(u32, u32)>>,
    pub began: Instant,
}
impl Rig {
    pub fn new() -> Rig {
        let list = |n: &str| arg(n).unwrap_or_default();
        Rig {
            actor: arg("--do").map(|_| Actor::new()),
            keys: list("--type").split_whitespace().filter_map(|w| w.split_once(':').and_then(|(t, k)| Some((t.parse().ok()?, k.to_string())))).collect(),
            up: vec![],
            pics: list("--pics").split(',').filter_map(|p| p.parse().ok()).collect(),
            all: vec![],
            size: (0, 0),
            sec: num("--sec", f32::INFINITY),
            shown: crate::sys::stage::grain().then(Vec::new),
            began: Instant::now(),
        }
    }
}
fn code(k: &str) -> Option<u16> {
    Some(match k {
        "esc" => ESC,
        "ok" => 0x1C,
        "back" => 0x0E,
        "up" => 0x148,
        "down" => 0x150,
        "left" => 0x14B,
        "right" => 0x14D,
        "w" => W,
        "a" => A,
        "s" => S,
        "d" => D,
        "f3" => F3,
        "f11" => F11,
        "f12" => F12,
        "sing" => win::LEFT,
        "wheel+" => win::WHEEL_UP,
        "wheel-" => win::WHEEL_DOWN,
        _ => return None,
    })
}
impl App {
    pub fn for_tests(&mut self) {
        if let Some(p) = arg("--at").filter(|p| places::ALL.contains(&p.as_str())) {
            let t = std::mem::take(&mut self.j.trace);
            self.j = Journey::from(&p, t, self.j.round);
            (self.eyes, self.name) = (Eyes::Shut(0.0), 0.0);
        }
        self.set.sharp = num("--sharp", self.set.sharp as f32) as u8;
        self.set.vsync &= !flag("--fast");
        self.set.cap = num("--cap", self.set.cap as f32) as u32;
    }
    /// Keys nobody has pressed: `1.5:esc`, `2:point,960,540`, `2.1:click,960,540`, `3:blur`, `4:focus`, `5:size,1280,720`, `6:lost`
    pub fn pretend(&mut self, out: &mut Vec<Ev>) {
        for k in self.rig.up.drain(..) {
            out.push(Ev::Key(k, false));
        }
        while self.rig.keys.first().is_some_and(|k| k.0 <= self.t) {
            let (_, k) = self.rig.keys.remove(0);
            let w: Vec<&str> = k.split(',').collect();
            let n = |i: usize| w.get(i).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
            match w[0] {
                "point" => win::ghost_point(n(1), n(2)),
                "click" => {
                    win::ghost_point(n(1), n(2));
                    self.menu.point((n(1), n(2)), &mut self.set.clone(), &self.view());
                    out.extend([Ev::Point(true), Ev::Point(false)]);
                }
                "blur" => {
                    self.win.focus = false;
                    out.push(Ev::Focus(false));
                }
                "focus" => {
                    self.win.focus = true;
                    out.push(Ev::Focus(true));
                }
                "size" => self.win.toss(win::Toss::Size(n(1), n(2))),
                "min" => self.win.toss(win::Toss::Down),
                "max" => self.win.toss(win::Toss::Up),
                "lost" => {
                    println!("{:.2} s: everything on the graphics chip is made again", self.t);
                    let t = Instant::now();
                    let r = self.graphics();
                    println!("   {:.0} ms {r:?}", t.elapsed().as_secs_f32() * 1000.0);
                }
                name => match code(name) {
                    Some(c) => {
                        out.push(Ev::Key(c, true));
                        self.rig.up.push(c);
                    }
                    None => println!("no such key: {name}"),
                },
            }
        }
    }
    pub fn acted(&mut self, hands: Hands, dt: f32) -> Hands {
        if self.menu.open || self.lid > 0.6 {
            return hands;
        }
        match &mut self.rig.actor {
            Some(a) => a.act(&self.j, dt),
            None => hands,
        }
    }
    pub fn photograph(&mut self) {
        if self.t > self.rig.sec {
            self.eyes = Eyes::Closing(Then::Leave);
            self.lid = 1.0;
        }
        if let (Some(l), Some(g)) = (self.rig.shown.as_mut().filter(|_| self.t > 2.0), &self.gfx)
            && let Some(s) = g.shown().filter(|s| s.1 != 0 && l.last() != Some(s))
        {
            l.push(s);
        }
        if self.rig.pics.first().is_some_and(|p| *p <= self.t) {
            self.rig.pics.remove(0);
            if let Some(g) = &self.gfx {
                // (all pictures of one sheet are the same size)
                if self.rig.size == (0, 0) {
                    self.rig.size = (g.w, g.h);
                }
                if self.rig.size == (g.w, g.h) {
                    self.rig.all.push(g.grab());
                    println!("{:6.2} s  {}  {:?}", self.t, self.j.here().id(), self.j.me.at());
                }
            }
        }
    }
    /// `--strict`: what Windows did not like about how the graphics card was spoken to.
    pub fn complain(&self, when: &str) {
        if let Some(g) = self.gfx.as_ref().filter(|_| flag("--strict")) {
            let l = g.complaints();
            println!("Windows complained {} times {when}", l.iter().map(|l| l.1).sum::<usize>());
            for (say, n) in l.iter().take(12) {
                println!("   {n:4} times: {say}");
            }
        }
    }
    pub fn after_tests(&mut self) {
        self.complain("while one played");
        if let Some(l) = &self.rig.shown {
            // (Windows itself puts such a small window into the picture of the whole screen, and does not do so quite evenly: one in a hundred
            // turns is not right even if one does everything as one should)
            let steps = l.windows(2).map(|w| (w[1].0.wrapping_sub(w[0].0) as i32, w[1].1.wrapping_sub(w[0].1) as i32));
            let (all, turns, again, never) = steps.fold((0, 0, 0, 0), |s, (p, t)| (s.0 + p, s.1 + t, s.2 + (t - p).max(0), s.3 + (p - t).max(0)));
            println!("on the screen: {all} pictures in {turns} of its turns. {again} turns showed the one before once more, and {never} pictures nobody saw. (Windows was asked for every picture and had something new to say {} times)", l.len());
        }
        println!("{} px, scale {:.2}, {} Hz", self.win.size().0 * self.win.size().1, self.finder.scale, self.win.hertz());
        if let Some(a) = &self.audio {
            use std::sync::atomic::Ordering::Relaxed;
            println!("sound: {} gaps, {:.1} % of one processor", a.link.gaps.load(Relaxed), a.link.load.load(Relaxed) as f32 / 1000.0);
        }
        if !self.rig.all.is_empty() {
            let (w, h) = self.rig.size;
            let _ = sheet(&arg("--out").unwrap_or("target/out/a.png".into()), w, h, num("--cols", 2.0) as u32, &self.rig.all);
        }
    }
}
