//! For whoever works on the game. Nothing in here ever opens a window, makes a sound or touches the mouse.
//!
//!     phosphene --shot place [--out a.png] [--size 1280x720] [--t 3] [--cam x,y,z,yaw,pitch;...] [--axis .5] [--still 1]
//!     phosphene --film place --from 0 --to 20 --n 12 [--do "2w 1.5wr90 1s ..."]    pictures of the game being played
//!               [--exact] the same every time, to the last number   [--truth] what they would be if one had looked at each for a while
//!               [--shaders folder] with other shaders than the ones of the game
//!     phosphene --time place [--t 3] [--cam ...]        how long the chip needs for it
//!     phosphene --time place --do "..." [--t 3] [--sec 1]        the same while somebody does something, and when it was slowest
//!                                                               [--hold] only that one moment, to compare
//!     phosphene --hear place --do "..." --to 60 --out a.wav     what one would have heard, as a file
//!
//!     phosphene --roam place --to 600 [--seed 1] [--hz 60]      somebody goes wherever they like, and complains about walls nobody can see
//!     phosphene --flashes place --do "..." --to 60               does anything flicker in a way that is not good for some people?
//!     phosphene --jumps place --do "..." --to 60 [--hz 60] [--out a.png]     does anything jump or pop up from one picture to the next?
//!     phosphene --through place [--to 180]                       does the other light lead everybody out of it, however they arrive?
//!
//!     phosphene --backstage --play --sec 20 --home folder [--at place] [--do "..."] [--type "1:esc 1.5:down 2:ok"] [--pics 1,2,3]
//!                                                               the real game with a real window, on a desktop nobody sees
//!     phosphene --play --grain --sec 20 --home folder ...       the same on the real screen, but only one pixel of it: how evenly it gets there
//!               [--soft] without a graphics card, which does as it is told
//!
//! What to do, one word after the other: seconds, then what is held: w a s d (up) (down) = u n, f fast, x sing, then
//! r90 l45 h20 b20 degrees per second to the right, left, up (high), down (below), q1 e1 along the hidden direction,
//! g go after the other light, o look at it and stay where one is
use crate::args::{arg, flag, num};
use crate::game::{Hands, Journey};
use crate::gfx::*;
use glam::{Quat, Vec3};
use std::path::Path;

#[path = "../../build/shade.rs"]
#[allow(dead_code)]
mod shade;
mod flicker;
mod jumps;

pub fn run() -> Option<i32> {
    if flag("--backstage") {
        return Some(crate::sys::stage::play());
    }
    let r = if let Some(p) = arg("--shot") {
        shot(&p)
    } else if let Some(p) = arg("--film") {
        film(&p)
    } else if flag("--skin") {
        skin()
    } else if flag("--letters") {
        letters()
    } else if flag("--dawn") {
        dawn()
    } else if let Some(p) = arg("--time") {
        time(&p)
    } else if let Some(p) = arg("--hear") {
        hear(&p)
    } else if let Some(p) = arg("--roam") {
        roam(&p)
    } else if let Some(p) = arg("--flashes") {
        flashes(&p)
    } else if let Some(p) = arg("--jumps") {
        jumps(&p)
    } else if let Some(p) = arg("--through") {
        through(&p)
    } else {
        if !flag("--play") {
            println!("nothing to do: --play opens the game");
            return Some(2);
        }
        return None;
    };
    Some(match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            1
        }
    })
}
/// The programs as they are in the folder right now, not as they were when the game was built.
pub fn fresh() -> Result<Codes, String> {
    let home = Path::new(env!("CARGO_MANIFEST_DIR"));
    // (somebody who wants to try something does not have to touch the ones of the game)
    let root = arg("--shaders").map_or(home.join("shaders"), Into::into);
    let jobs = shade::jobs(&root);
    shade::all(&root, &shade::cache(home), &jobs, !flag("--quick"), |j, s, say| {
        if s > 1.0 {
            println!("{:>6.1} s  {}", s, j.name);
        }
        for l in say.lines().filter(|l| l.contains("warning") && !l.contains("X3571") && !l.contains("X4000")) {
            println!("{l}");
        }
    })
}
fn size() -> (u32, u32) {
    arg("--size").and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((1280, 720))
}
/// yaw to the right, pitch up, in degrees
pub fn facing(yaw: f32, pitch: f32) -> Quat {
    Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(-pitch.to_radians())
}
fn cams() -> Option<Vec<(Vec3, f32, f32)>> {
    Some(
        arg("--cam")?
            .split(';')
            .map(|c| {
                let v: Vec<f32> = c.split(',').filter_map(|v| v.trim().parse().ok()).collect();
                let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
                (Vec3::new(g(0), g(1), g(2)), g(3), g(4))
            })
            .collect(),
    )
}
/// Several pictures in one, side by side.
pub fn sheet(path: &str, w: u32, h: u32, cols: u32, all: &[Vec<u8>]) -> Result<(), String> {
    let cols = cols.min(all.len() as u32).max(1);
    let rows = (all.len() as u32).div_ceil(cols);
    let mut o = vec![0u8; (w * cols * h * rows * 4) as usize];
    for (i, p) in all.iter().enumerate() {
        let (cx, cy) = (i as u32 % cols * w, i as u32 / cols * h);
        for y in 0..h {
            let (a, b) = ((y * w * 4) as usize, (((cy + y) * w * cols + cx) * 4) as usize);
            o[b..b + (w * 4) as usize].copy_from_slice(&p[a..a + (w * 4) as usize]);
        }
    }
    png(path, w * cols, h * rows, &o).map_err(|e| e.to_string())
}
/// Music for the eyes only: something for the places to move to while there is no sound.
fn pretend(t: f32) -> ([f32; 16], f32) {
    let beat = t * 1.2;
    let one = |i: usize| {
        let often = 0.5 + i as f32 * 0.25;
        let x = (beat * often + i as f32 * 0.37).fract();
        (-x * 3.0).exp() * 0.8 * (1.0 - (-x / (often * 1.2 * 0.045)).exp())
    };
    (std::array::from_fn(one), beat)
}
struct Play {
    g: Gfx,
    j: Journey,
    t: f32,
    /// somebody who really plays, if one wants to hear it, and what has been heard until now
    desk: Option<crate::audio::Desk>,
    wav: Vec<f32>,
    /// seconds spent on it
    spent: f32,
}
impl Play {
    fn new(place: &str, w: u32, h: u32) -> Result<Play, String> {
        let mut g = Gfx::new(None, w, h, &fresh()?).map_err(|e| e.to_string())?;
        g.scale = num("--scale", 0.75);
        if place == "line" {
            // an album to look at: two pages from every place
            g.rank(-7);
            let mut p = Play { g, j: Journey::new(place), t: 0.0, desk: None, wav: vec![], spent: 0.0 };
            for (k, name) in crate::game::places::ALL.iter().take(8).enumerate() {
                for half in 0..2 {
                    p.j = Journey::new(name);
                    p.j.axis.want = half as f32;
                    for _ in 0..100 + 260 * half {
                        p.step(1.0 / 30.0, Hands { turn: [0.004 * half as f32, 0.0], wish: glam::Vec3::Z * 0.6, ..Default::default() });
                    }
                    p.g.remember(k as u32 * 2 + half);
                }
            }
            g = p.g;
        }
        let mut j = Journey::new(place);
        if place == "line" {
            j.trace.photos = (0..16).map(|i| (0, i)).collect();
        }
        j.trip = num("--trip", 0.6);
        Ok(Play { g, j, t: 0.0, desk: None, wav: vec![], spent: 0.0 })
    }
    /// One step on, with a picture or without
    fn step(&mut self, dt: f32, hands: Hands) {
        self.t += dt;
        let (env, beat) = self.desk.as_ref().map_or_else(|| pretend(self.t), |d| (d.env, d.beat as f32));
        let g = &mut self.g;
        self.j.hear(g.me());
        self.j.tick(dt, hands, &env, beat);
        if let Some(d) = &mut self.desk {
            d.hear(self.j.heard(), &self.j.cues);
            let n = ((self.t * crate::audio::RATE) as usize).saturating_sub(self.wav.len() / 2).next_multiple_of(64);
            let from = self.wav.len();
            self.wav.resize(from + n * 2, 0.0);
            let t = std::time::Instant::now();
            d.render(&mut self.wav[from..]);
            self.spent += t.elapsed().as_secs_f32();
        }
        self.j.cues.clear();
        self.j.shot(&env, beat, |s| g.draw(s));
        if let Some(page) = self.j.snap {
            g.remember(page);
        }
        g.present(false);
        // (`--exact`: whatever comes back from the chip comes back after the same number of pictures, every time)
        if flag("--exact") { g.finish() } else { g.pace() }
    }
}
fn said(g: &Gfx) -> String {
    format!("{:.2} ms  {}", g.gpu_ms, STEPS.iter().zip(g.gpu_step).map(|(n, t)| format!("{n} {t:.2}")).collect::<Vec<_>>().join("  "))
}
fn shot(place: &str) -> Result<(), String> {
    let (w, h) = size();
    let mut p = Play::new(place, w, h)?;
    p.g.rank(-7);
    let t = num("--t", 3.0);
    let mut hands = Hands::default();
    p.j.axis.want = num("--axis", 0.0);
    while p.t < t {
        // (a tiny move keeps the eye from growing still)
        hands.turn[0] = if (p.t * 30.0) as i32 % 2 == 0 { 2e-5 } else { -2e-5 };
        p.step(1.0 / 60.0, hands);
    }
    let mut all = vec![];
    let cams = cams().unwrap_or_default();
    for i in 0..cams.len().max(1) {
        for _ in 0..num("--n", 48.0) as i32 {
            if let Some((at, yaw, pitch)) = cams.get(i) {
                p.j.stand(*at, facing(*yaw, *pitch));
            }
            p.j.still = num("--still", 0.0);
            p.step(1.0 / 240.0, hands);
        }
        p.g.finish();
        all.push(p.g.grab());
        println!("{}  {:.1?}", said(&p.g), p.j.me.at());
    }
    sheet(&arg("--out").unwrap_or("target/out/a.png".into()), w, h, num("--cols", 2.0) as u32, &all)
}
fn script(what: &str) -> Vec<(f32, Hands, u8)> {
    what.split_whitespace()
        .map(|w| {
            let mut h = Hands::default();
            let cut = w.find(|c: char| c.is_alphabetic()).unwrap_or(w.len());
            let long: f32 = w[..cut].parse().unwrap_or(1.0);
            let mut rest = &w[cut..];
            let mut after = 0;
            while let Some(c) = rest.chars().next() {
                rest = &rest[c.len_utf8()..];
                let n = rest.find(|c: char| c.is_alphabetic()).unwrap_or(rest.len());
                let v: f32 = rest[..n].parse().unwrap_or(1.0);
                rest = &rest[n..];
                match c {
                    'w' => h.wish.z += 1.0,
                    's' => h.wish.z -= 1.0,
                    'd' => h.wish.x += 1.0,
                    'a' => h.wish.x -= 1.0,
                    'u' => h.wish.y += 1.0,
                    'n' => h.wish.y -= 1.0,
                    'f' => h.fast = true,
                    'x' => h.sing = true,
                    'r' => h.turn[0] += v.to_radians(),
                    'l' => h.turn[0] -= v.to_radians(),
                    'h' => h.turn[1] += v.to_radians(),
                    'b' => h.turn[1] -= v.to_radians(),
                    'e' => h.push += v,
                    'q' => h.push -= v,
                    'g' => after = 2,
                    'o' => after = 1,
                    _ => {}
                }
            }
            (long, h, after)
        })
        .collect()
}
/// Somebody who does what the script says.
pub struct Actor {
    plan: std::vec::IntoIter<(f32, Hands, u8)>,
    left: f32,
    hands: Hands,
    after: u8,
}
impl Actor {
    pub fn new() -> Actor {
        Actor::by(&arg("--do").unwrap_or_default())
    }
    fn by(what: &str) -> Actor {
        Actor { plan: script(what).into_iter(), left: 0.0, hands: Hands::default(), after: 0 }
    }
    pub fn act(&mut self, j: &Journey, dt: f32) -> Hands {
        self.left -= dt;
        while self.left <= 0.0 {
            let Some((t, h, a)) = self.plan.next() else {
                self.left = 1e9;
                (self.hands, self.after) = (Hands::default(), 0);
                break;
            };
            self.left += t;
            (self.hands, self.after) = (h, a);
        }
        let mut now = self.hands;
        now.turn = [self.hands.turn[0] * dt, self.hands.turn[1] * dt];
        if self.after > 0 {
            // like somebody who has seen it and goes there: not at once, and never exactly
            let v = j.me.rot.inverse() * (j.guide.at - j.me.at());
            let most = 1.9 * dt;
            now.turn[0] += (v.x.atan2(v.z) * 2.4 * dt).clamp(-most, most);
            now.turn[1] += (v.y.atan2(v.x.hypot(v.z)) * 1.6 * dt).clamp(-most, most);
            if self.after == 2 && v.z > 0.0 {
                now.wish.z = if v.length() > 3.2 { 1.0 } else { 0.35 };
            }
        }
        now
    }
}
fn film(place: &str) -> Result<(), String> {
    let (w, h) = arg("--size").map_or((640, 360), |_| size());
    let start = || -> Result<(Play, Actor), String> {
        let mut p = Play::new(place, w, h)?;
        p.g.rank(-7);
        if let Some(c) = cams()
            && let Some((at, yaw, pitch)) = c.first()
        {
            p.j.stand(*at, facing(*yaw, *pitch));
        }
        Ok((p, Actor::new()))
    };
    let (mut p, mut who) = start()?;
    let (from, to, n) = (num("--from", 0.0), num("--to", 12.0), num("--n", 12.0).max(1.0));
    let hz = num("--hz", 60.0);
    let mut all = vec![];
    let mut due = from;
    while p.t < to + 0.01 && (all.len() as f32) < n {
        let now = who.act(&p.j, 1.0 / hz);
        p.step(1.0 / hz, now);
        if flag("--steps") && p.t >= from {
            let m = &p.j.me;
            // (when, where, how fast, which way is up and how far the nearest thing is, which way one looks: seen from above, and up)
            let (a, u) = (m.ahead(), m.up.truncate());
            println!("{:.5} {:.6} {:.6} {:.6}  {:.4} {:.4} {:.4}  {:.4} {:.4} {:.4} {:.4}  {:.5} {:.5}", p.t, m.pos.x, m.pos.y, m.pos.z, m.vel.x, m.vel.y, m.vel.z, u.x, u.y, u.z, m.up.w, a.x.atan2(a.z).to_degrees(), a.dot(u).clamp(-1.0, 1.0).asin().to_degrees());
        }
        if p.t >= due {
            if flag("--truth") {
                // time stands still, and one looks until nothing changes any more: what the picture should have been
                for _ in 0..90 {
                    p.step(1e-8, Hands::default());
                }
            }
            p.g.finish();
            all.push(p.g.grab());
            println!("{:5.1} s  {}  {} {:.1?}", p.t, said(&p.g), p.j.here().id(), p.j.me.at());
            due += (to - from) / (n - 1.0).max(1.0);
            if flag("--truth") && (all.len() as f32) < n {
                // (looking for so long changes a little of what comes after: so for the next one everything from the start)
                (p, who) = start()?;
            }
        }
    }
    if flag("--album") {
        let pages: Vec<_> = (0..ALBUM.2).filter_map(|i| p.g.photo(i)).collect();
        sheet("target/out/album.png", ALBUM.0, ALBUM.1, 4, &pages)?;
    }
    sheet(&arg("--out").unwrap_or("target/out/a.png".into()), w, h, num("--cols", 3.0) as u32, &all)
}
/// The game played as fast as it goes, and everything one would hear as a file. No loudspeaker is ever touched.
fn hear(place: &str) -> Result<(), String> {
    let mut p = Play::new(place, 320, 180)?;
    p.g.rank(-7);
    let t = std::time::Instant::now();
    let waves = std::sync::Arc::new(crate::audio::Waves::new());
    println!("{:.0} ms for the waves", t.elapsed().as_secs_f32() * 1000.0);
    p.desk = Some(crate::audio::Desk::new(waves));
    let (from, to, hz) = (num("--from", 0.0), num("--to", 60.0), 60.0);
    if let Some(c) = cams()
        && let Some((at, yaw, pitch)) = c.first()
    {
        p.j.stand(*at, facing(*yaw, *pitch));
    }
    let mut who = Actor::new();
    let (mut most, mut was) = (0, String::new());
    while p.t < to {
        let now = who.act(&p.j, 1.0 / hz);
        p.step(1.0 / hz, now);
        most = most.max(p.desk.as_ref().map_or(0, |d| d.busy().1));
        if p.j.here().id() != was {
            was = p.j.here().id().into();
            println!("{:6.1} s  {was}", p.t);
        }
    }
    let first = (from * crate::audio::RATE) as usize * 2;
    let l = &p.wav[first.min(p.wav.len())..];
    let peak = l.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    println!("peak {peak:.3}, at most {most} things at once, {:.1} % of one processor", p.spent / p.t * 100.0);
    wav(&arg("--out").unwrap_or("target/out/a.wav".into()), l).map_err(|e| e.to_string())
}
/// Somebody does something of their own at first, and then follows the other light. Does it lead them out of here, and how long does that take?
fn through(place: &str) -> Result<(), String> {
    const WAYS: [&str; 24] = [
        "1g", "2r30", "2l30", "3w", "4w1r20", "4w1l20", "6", "2r90 2w", "2l90 2w", "5wf", "3wa", "3wd", "3wr40", "3wl40", "6wr20", "6wl20", "8wfr30", "8wfl30", "4s", "2r180 5w", "10wr10", "10wl10", "7w", "9wfr15",
    ];
    let to = num("--to", 220.0);
    // and as many who first look around on their own for half a minute, always the same ones
    let mut r = num("--seed", 1.0) as u32;
    let mut any = |n: usize| {
        r = r.wrapping_mul(1664525).wrapping_add(1013904223);
        (r >> 16) as usize % n
    };
    let mut wild = || (0..8).map(|_| format!("{}{}{}{}{}", 2 + any(4), ["w", "wf", "w", "wa", "wd", "s"][any(6)], ["", "u", "n"][any(3)], ["r", "l"][any(2)], any(60))).collect::<Vec<_>>().join(" ");
    let ways: Vec<String> = WAYS.iter().map(|w| w.to_string()).chain(std::iter::repeat_with(&mut wild).take(24)).collect();
    let one = |way: &str| -> Result<f32, String> {
        let mut p = Play::new(place, 320, 180)?;
        p.g.rank(-7);
        let mut who = Actor::by(&format!("{way} 9999g"));
        while p.t < to && p.j.here().id() == place {
            let now = who.act(&p.j, 1.0 / 60.0);
            p.step(1.0 / 60.0, now);
        }
        Ok(p.t)
    };
    // (the first one alone: whatever has changed is compiled only once)
    let mut all = vec![one(&ways[0])];
    for l in ways[1..].chunks(6) {
        std::thread::scope(|s| {
            let l: Vec<_> = l.iter().map(|w| s.spawn(move || one(w))).collect();
            all.extend(l.into_iter().map(|h| h.join().unwrap_or(Err("it broke".into()))));
        });
    }
    let mut all: Vec<(f32, &String)> = all.into_iter().zip(&ways).map(|(t, w)| Ok((t?, w))).collect::<Result<_, String>>()?;
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let lost = all.iter().filter(|a| a.0 >= to).count();
    // (the slowest ones are the ones to look at)
    for (t, way) in &all[..lost.max(3)] {
        println!("{} {way}", if *t < to { format!("{t:6.1} s") } else { "   never".into() });
    }
    println!("{place}: {lost} of {} did not get out within {to:.0} s. Half of them needed {:.1} s", all.len(), all[all.len() / 2].0);
    if lost > 0 { Err("it does not lead everybody out".into()) } else { Ok(()) }
}
/// Goes through it and tells when anything flashes.
fn flashes(place: &str) -> Result<(), String> {
    let mut p = Play::new(place, flicker::SIZE.0 as u32, flicker::SIZE.1 as u32)?;
    p.g.rank(-7);
    let (to, hz) = (num("--to", 60.0), num("--hz", 60.0));
    let (mut who, mut eye) = (Actor::new(), flicker::Flicker::new());
    let (mut was, mut sum) = (String::new(), vec![]);
    // a stretch in which something flashes too often: from, until, how much of the picture at worst, when that was
    let mut bout: Option<(f32, f32, f32, f32)> = None;
    while p.t < to {
        let now = who.act(&p.j, 1.0 / hz);
        p.step(1.0 / hz, now);
        p.g.finish();
        if p.j.here().id() != was {
            was = p.j.here().id().into();
            sum.push((was.clone(), p.t, 0, 0.0f32, 0.0f32));
        }
        let told = eye.look(&p.g.grab(), p.t);
        if let Some(s) = sum.last_mut() {
            (s.2, s.3, s.4) = (s.2.max(told.most), s.3.max(told.bad), s.4 + if told.bad > 0.0 { 1.0 / hz } else { 0.0 });
        }
        if told.bad > 0.0 {
            let b = bout.get_or_insert((p.t, p.t, 0.0, p.t));
            b.1 = p.t;
            if told.bad > b.2 {
                (b.2, b.3) = (told.bad, p.t);
            }
        } else if let Some((from, until, bad, at)) = bout.take_if(|b| p.t - b.1 > 0.7) {
            println!("{from:6.1} .. {until:6.1} s  {was:8} flashes more than three times a second, most of all before {at:.2} ({:.0} % of the picture)", bad * 100.0);
        }
    }
    for (name, from, most, bad, long) in sum {
        println!("{from:6.1} s  {name:8} at most {most} flashes in a second{}", if bad > 0.0 { format!("  << TOO MANY for {long:.1} s, in {:.0} % of the picture", bad * 100.0) } else { String::new() });
    }
    Ok(())
}
fn jumps(place: &str) -> Result<(), String> {
    let mut p = Play::new(place, flicker::SIZE.0 as u32, flicker::SIZE.1 as u32)?;
    p.g.rank(-7);
    let (to, hz) = (num("--to", 60.0), num("--hz", 60.0));
    let (mut who, mut eye, mut all) = (Actor::new(), jumps::Jumps::default(), vec![]);
    let (mut was, mut since) = (String::new(), vec![]);
    // (every so many seconds: where everybody is)
    let (every, mut next) = (num("--where", 1e9), 0.0);
    while p.t < to {
        let now = who.act(&p.j, 1.0 / hz);
        p.step(1.0 / hz, now);
        p.g.finish();
        if p.j.here().id() != was {
            was = p.j.here().id().into();
            println!("{:7.2} s  {was}", p.t);
            since.push((p.t, was.clone()));
        }
        if p.t >= next {
            next = p.t + every;
            println!("{:7.2} s  {}", p.t, p.j.whereabouts());
        }
        if let Some(j) = eye.look(p.g.grab(), p.t) {
            let place = since.iter().rev().find(|s| s.0 <= j.t).map_or("", |s| &s.1);
            println!("{:7.2} s  {place:7} jumps in {:4.1} % of the picture, most of all {:?}: by {:.0} instead of {:.0}", j.t, j.much * 100.0, j.at, j.by, j.usual);
            all.push((j.much * (j.by - j.usual), j.t, j.pics));
        }
    }
    println!("{} jumps in {:.0} s", all.len(), p.t);
    // (the largest first. A single field at the edge of the picture is mostly something that comes in quickly)
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.truncate(12);
    let pics: Vec<_> = all.into_iter().flat_map(|a| a.2).collect();
    if pics.is_empty() { Ok(()) } else { sheet(&arg("--out").unwrap_or("target/out/jumps.png".into()), flicker::SIZE.0 as u32, flicker::SIZE.1 as u32, 4, &pics) }
}
/// Somebody who goes wherever they like. Whenever they cannot get on they look around: is there really something in the way?
fn roam(place: &str) -> Result<(), String> {
    let mut p = Play::new(place, 320, 180)?;
    p.g.rank(-7);
    let mut dice = crate::game::Dice(num("--seed", 1.0) as u32 * 7919 + 3);
    let (to, hz) = (num("--to", 300.0), num("--hz", 60.0));
    let dt = 1.0 / hz;
    let stay = flag("--stay");
    let (mut left, mut hands, mut spin) = (0.0, Hands::default(), [0.0f32; 2]);
    let (mut last, mut went, mut wanted) = (p.j.me.at(), 0.0f32, 0.0f32);
    let (mut held, mut ghosts, mut was, mut all) = (0, 0, String::new(), vec![]);
    let mut path = 0.0f32;
    let mut steps = std::collections::VecDeque::<String>::new();
    while p.t < to {
        left -= dt;
        if left <= 0.0 {
            // a new idea
            left = dice.between(0.6, 4.0);
            hands = Hands::default();
            hands.wish = match dice.roll() {
                r if r < 0.72 => Vec3::Z,
                r if r < 0.80 => Vec3::X,
                r if r < 0.88 => -Vec3::X,
                r if r < 0.94 => -Vec3::Z,
                _ => Vec3::ZERO,
            };
            hands.wish.y = match dice.roll() {
                r if r < 0.12 => 1.0,
                r if r < 0.24 => -1.0,
                _ => 0.0,
            };
            hands.fast = dice.roll() < 0.4;
            hands.sing = dice.roll() < 0.12;
            hands.push = if dice.roll() < 0.2 { dice.between(-1.0, 1.0) } else { 0.0 };
            let v = p.j.me.rot.inverse() * (p.j.guide.at - p.j.me.at());
            spin = if dice.roll() < 0.35 {
                [v.x.atan2(v.z) / left.max(0.5), v.y.atan2(v.x.hypot(v.z)) / left.max(0.5)]
            } else {
                // (looks up as often as down, and comes back to the horizon)
                let level = p.j.me.ahead().dot(p.j.me.up.truncate()).clamp(-1.0, 1.0).asin();
                [dice.between(-1.4, 1.4), dice.between(-0.6, 0.6) - level * 0.4]
            };
        }
        let mut now = hands;
        now.turn = [spin[0] * dt, spin[1] * dt];
        let id = p.j.here().id().to_string();
        p.step(dt, now);
        if p.j.here().id() != was {
            was = p.j.here().id().into();
            println!("{:6.1} s  {was}", p.t);
            (went, wanted) = (0.0, 0.0);
        }
        if stay && was != place {
            println!("        left it: once more from the start");
            p.j = Journey::new(place);
            continue;
        }
        let at = p.j.me.at();
        let d = (at - last).length() / p.j.here().unit();
        last = at;
        if steps.len() > 40 {
            steps.pop_front();
        }
        steps.push_back(format!("            {:.3} at {:.2?} speed {:.2?} up {:.2?} wants {:.1?} fast {}", p.t, at, p.j.me.vel.truncate(), p.j.me.up, now.wish, now.fast));
        if id != p.j.here().id() || d > 0.5 {
            continue;
        }
        path += d;
        let ask = now.wish.length() > 0.0;
        (went, wanted) = if ask { (went * (1.0 - 2.0 * dt) + d, wanted * (1.0 - 2.0 * dt) + dt) } else { (0.0, 0.0) };
        if wanted > 0.42 && went < 0.10 * wanted {
            held += 1;
            // ---- is there anything?
            let (mut nearest, mut n) = (f32::INFINITY, 0);
            let (mut yaw, mut look) = (0.0f32, now);
            while n < 150 {
                look = Hands::default();
                look.turn = [0.61, if n % 25 < 12 { 0.24 } else { -0.24 }];
                yaw += 0.61;
                p.step(dt, look);
                n += 1;
                if n > 6 && p.j.me.gaze.w > 1e-3 {
                    nearest = nearest.min(p.j.me.gaze.w);
                }
            }
            let _ = (yaw, look);
            let here = p.j.me.up.w;
            let ghost = nearest > here * 1.5 + 0.15 * p.j.here().unit() / 7.0;
            if ghost {
                ghosts += 1;
            }
            println!("{:6.1} s  {}  cannot get on at {:.2?}, wants {:.1?}, looks {:.2?}: nearest thing to be seen {nearest:.2}, the ground says {here:.3}{}", p.t, was, at, now.wish, p.j.me.ahead(), if ghost { "   <---- NOTHING THERE" } else { "" });
            if ghost && flag("--why") {
                steps.iter().for_each(|l| println!("{l}"));
            }
            if ghost && all.len() < 6 {
                p.g.finish();
                all.push(p.g.grab());
            }
            (went, wanted, left, last) = (0.0, 0.0, 0.0, p.j.me.at());
        }
    }
    println!("{held} times something was in the way, {ghosts} times nothing one could see; {:.0} % of the time on the move", path / p.t * 100.0);
    if !all.is_empty() {
        sheet(&arg("--out").unwrap_or("target/out/roam.png".into()), 320, 180, 3, &all)?;
    }
    Ok(())
}
/// Sixteen bits, two channels.
fn wav(path: &str, l: &[f32]) -> std::io::Result<()> {
    let n = l.len() as u32 * 2;
    let rate = crate::audio::RATE as u32;
    let mut o = Vec::with_capacity(n as usize + 44);
    o.extend(b"RIFF");
    o.extend((n + 36).to_le_bytes());
    o.extend(b"WAVEfmt ");
    for v in [16u32, 1 | 2 << 16, rate, rate * 4, 4 | 16 << 16] {
        o.extend(v.to_le_bytes());
    }
    o.extend(b"data");
    o.extend(n.to_le_bytes());
    o.extend(l.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    if let Some(d) = Path::new(path).parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(path, o)
}
/// Every letter there is, in several sizes, and one word while it is being written.
fn letters() -> Result<(), String> {
    let (w, h) = size();
    let mut p = Play::new("grey", w, h)?;
    let pen = |size: f32, done: f32| ink::Pen { size, thick: (size * 0.045).max(0.55), glow: size * 0.35, col: glam::Vec4::new(0.8, 0.75, 1.0, 1.0), done };
    let v = |x: f32, y: f32| glam::Vec2::new(x, y);
    for _ in 0..3 {
        let m = &mut p.j.marks;
        m.clear();
        for (i, l) in ["abcdefghijklm", "nopqrstuvwxyz", "0123456789 .-+/% <> \u{2190}\u{2191}\u{2192}\u{2193} \u{1} \u{2} \u{3}", "phosphene"].iter().enumerate() {
            ink::write(m, l, v(60.0, 90.0 + 110.0 * i as f32), pen(42.0, 1.0));
        }
        for (i, l) in ["go on", "places", "settings", "leave", "quick brown foxes jump over the lazy dog"].iter().enumerate() {
            ink::write(m, l, v(60.0, 520.0 + 40.0 * i as f32), pen(14.0, 1.0));
            ink::write(m, l, v(660.0, 520.0 + 30.0 * i as f32), pen(9.0, 1.0));
        }
        for i in 0..6 {
            ink::write(m, "phosphene", v(660.0, 330.0 + 25.0 * i as f32), pen(11.0, i as f32 / 5.0));
        }
        p.step(1.0 / 60.0, Hands::default());
    }
    p.g.finish();
    sheet(&arg("--out").unwrap_or("target/out/a.png".into()), w, h, 1, &[p.g.grab()])
}
/// The small light one sees while everything is being prepared, if that takes as long as `--sec` says.
fn dawn() -> Result<(), String> {
    use crate::app::dawn::{Dawn, GO};
    use crate::sys::win::Paint;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    let ready = std::sync::Arc::new(AtomicU32::new(0));
    let mut d = Dawn::new(ready.clone());
    let (w, h) = size();
    let sec = num("--sec", 6.0);
    let (mut all, mut wide, mut t, mut spent) = (vec![], 0, 0.0, 0.0f32);
    loop {
        ready.store(if t > sec { GO } else { (10.99 * (t / sec - 0.1) / 0.9).max(0.0) as u32 }, Relaxed);
        let began = std::time::Instant::now();
        let Some((n, px)) = d.paint(1.0 / 60.0, (w as i32, h as i32)) else { break };
        spent = spent.max(began.elapsed().as_secs_f32());
        // (every so often one, and the end more closely)
        let every = if t > sec { 6 } else { 45 };
        if (t * 60.0).round() as i32 % every == 0 {
            wide = n as u32;
            all.push(px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255]).collect::<Vec<u8>>());
        }
        t += 1.0 / 60.0;
    }
    println!("{} pictures {wide} wide, at most {:.2} ms for one of them", all.len(), spent * 1000.0);
    sheet(&arg("--out").unwrap_or("target/out/a.png".into()), wide, wide, num("--cols", 5.0) as u32, &all)
}
/// The living pattern, now and a while later.
fn skin() -> Result<(), String> {
    let mut p = Play::new("grey", 320, 180)?;
    let mut all = vec![];
    for _ in 0..4 {
        p.g.finish();
        all.push(p.g.peek());
        for _ in 0..400 {
            p.step(1.0 / 30.0, Hands::default());
        }
    }
    sheet(&arg("--out").unwrap_or("target/out/a.png".into()), 512, 512, 4, &all)
}
/// The chip's time for a place, as large as on the screen.
/// The real thing: every picture of a walk, from the second `t` on.
fn walked(p: &mut Play, t: f32) -> Result<(), String> {
    p.g.rank(-7);
    let mut who = Actor::new();
    while p.t < t {
        let now = who.act(&p.j, 1.0 / 60.0);
        p.step(1.0 / 60.0, now);
    }
    p.g.finish();
    if flag("--hold") {
        // time stands still: the same picture again and again, and what it needs when nothing else is in the way
        let mut all = vec![];
        for i in 0..460 {
            p.step(1e-8, Hands::default());
            if i >= 60 && p.g.gpu_new {
                all.push((p.g.gpu_ms, p.g.gpu_step));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let m = &all[all.len() / 10];
        println!("{:.3} ms (middle {:.3})  {}  {} {:.1?}", m.0, all[all.len() / 2].0, STEPS.iter().zip(m.1).map(|(n, t)| format!("{n} {t:.2}")).collect::<Vec<_>>().join("  "), p.j.here().id(), p.j.me.at());
        return Ok(());
    }
    let (hz, end) = (num("--hz", 240.0), p.t + num("--sec", 1.0));
    let (mut all, mut bits) = (vec![], vec![]);
    while p.t < end {
        let now = who.act(&p.j, 1.0 / hz);
        p.step(1.0 / hz, now);
        if p.g.gpu_new {
            all.push((p.g.gpu_ms, p.g.gpu_step));
        }
        if all.len() >= (hz * 0.25) as usize || p.t >= end && !all.is_empty() {
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            // (not the middle one: other programs want something from the chip, too)
            bits.push((all[all.len() / 5], all[0].0, all[all.len() - 1].0, p.t, format!("{} {:.1?}", p.j.here().id(), p.j.me.at())));
            all.clear();
        }
    }
    let line = |m: &(f32, [f32; STEPS.len()])| STEPS.iter().zip(m.1).map(|(n, t)| format!("{n} {t:.2}")).collect::<Vec<_>>().join("  ");
    let count = bits.len();
    if count > 8 || arg("--rows").is_some() {
        println!("the slowest quarters of a second:");
        let mut by: Vec<_> = bits.iter().collect();
        by.sort_by(|a, b| b.0.0.total_cmp(&a.0.0));
        for b in by.iter().take(num("--rows", 5.0) as usize) {
            println!("  {:6.2} s  {:.2} ms (worst {:.2})  {}  {}", b.3, b.0.0, b.2, line(&b.0), b.4);
        }
    }
    bits.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
    let (m, best, worst) = (&bits[count / 2], bits.iter().map(|b| b.1).fold(1e9, f32::min), bits.iter().map(|b| b.2).fold(0.0, f32::max));
    println!("{:.2} ms (best {best:.2}, worst {worst:.2})  {}", m.0.0, line(&m.0));
    Ok(())
}
fn time(place: &str) -> Result<(), String> {
    let (w, h) = arg("--size").map_or((1920, 1080), |_| size());
    let mut p = Play::new(place, w, h)?;
    let t = num("--t", 3.0);
    if arg("--do").is_some() {
        return walked(&mut p, t);
    }
    while p.t < t {
        p.step(1.0 / 60.0, Hands::default());
    }
    for (at, yaw, pitch) in cams().unwrap_or(vec![{ let (a, r) = p.j.here().start(); let (y, x, _) = r.to_euler(glam::EulerRot::YXZ); (a, y.to_degrees(), -x.to_degrees()) }]) {
        let mut all: Vec<(f32, [f32; STEPS.len()])> = vec![];
        for i in 0..240 {
            p.j.stand(at, facing(yaw + i as f32 * 0.1, pitch));
            p.step(1.0 / 240.0, Hands { turn: [0.002, 0.0], ..Default::default() });
            if i > 60 {
                all.push((p.g.gpu_ms, p.g.gpu_step));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let m = all[all.len() / 2];
        println!("{:.2} ms (best {:.2}, worst {:.2})  {}", m.0, all[0].0, all[all.len() - 1].0, STEPS.iter().zip(m.1).map(|(n, t)| format!("{n} {t:.2}")).collect::<Vec<_>>().join("  "));
    }
    Ok(())
}
