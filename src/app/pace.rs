//! Even steps. A picture that comes half a thousandth of a second late must not look half a thousandth of a second later.
use std::time::Instant;

/// How much time a picture stands for: as much as one usually takes, and a little of what is owed.
///
/// (There once was a list of rules here: which one is late, which one is wild, to which turn of the screen it belongs. Each of them went by
/// what the others had decided before, and one wrong decision led to the next, for minutes. Now only the last pictures themselves are
/// asked. Whatever was decided is forgotten as soon as they are)
pub struct Steady {
    last: Option<Instant>,
    /// how long each of the last ones took
    seen: [f64; SEEN],
    i: usize,
    /// how long one usually takes
    usual: f64,
    /// so much more time has gone by than the pictures stood for
    owed: f64,
}
const SEEN: usize = 32;
/// From this part of a turn of the screen on a whole one has been missed. Less than that is only late, and nobody sees it: there is always
/// another picture in reserve, and the next one is all the shorter.
const MISSED: f64 = 0.8;
impl Steady {
    pub fn new() -> Steady {
        Steady { last: None, seen: [0.0; SEEN], i: 0, usual: 0.0, owed: 0.0 }
    }
    /// How long it really was, and how long it shall have been, in seconds. `held`: every picture waits for a turn of the screen. (Where none
    /// does it is seen as soon as it is done, and stands for just what went by)
    pub fn step(&mut self, now: Instant, hz: f32, held: bool) -> (f32, f32) {
        let real = self.last.map_or(1.0 / hz.max(20.0) as f64, |l| now.duration_since(l).as_secs_f64());
        self.last = Some(now);
        if !held {
            (self.i, self.owed) = (0, 0.0);
        }
        (real as f32, if held { self.even(real, hz) } else { real.min(0.1) } as f32)
    }
    fn even(&mut self, real: f64, hz: f32) -> f64 {
        let screen = 1.0 / hz.max(20.0) as f64;
        // (where a picture takes many turns, one more or less is not a whole one: it only trembles)
        let turn = |usual: f64| screen.min(usual).max(usual / 4.0);
        let mean = |l: &[f64]| l.iter().sum::<f64>() / l.len() as f64;
        let long = real.clamp(1e-5, 0.1);
        if self.i == 0 {
            (self.seen, self.usual) = ([screen; SEEN], screen);
        }
        self.seen[self.i % SEEN] = long;
        self.i += 1;
        // four in a row that are like each other but not like the others: another pace. (Unless hardly anything is owed: then they only make
        // up for one that came late)
        let mut four = [1, 2, 3, 4].map(|k| self.seen[(self.i + SEEN - k) % SEEN]);
        four.sort_by(f64::total_cmp);
        let other = mean(&four) - self.usual;
        let away = (self.owed + long - self.usual) * other.signum();
        if four[3] - four[0] < 0.1 * mean(&four) && other.abs() > 0.1 * self.usual && away > 0.4 * turn(self.usual) {
            (self.seen, self.usual) = ([mean(&four); SEEN], mean(&four));
        }
        // what is usual is the mean of them. What a late one has too much the next ones have too little, so all of them count, except for those
        // that are a whole turn away from the others. (From which others? From those that remain without the longest and the shortest)
        let mut l = self.seen;
        l.sort_by(f64::total_cmp);
        let others = mean(&l[SEEN / 8..SEEN - SEEN / 8]);
        let (n, sum) = l.iter().filter(|x| (*x - others).abs() < MISSED * turn(others)).fold((0.0, 0.0), |a, x| (a.0 + 1.0, a.1 + x));
        self.usual += (if n > 0.0 { sum / n } else { others } - self.usual) * 0.4;
        // so much is owed if this one stands for what is usual. If that is a turn or more, and because of this very one, a turn has been
        // missed (or it was there a turn sooner, where one usually takes two), and it stands for all that went by, less what those before it
        // were ahead. (If they were behind, that does not come on top of it, or it would be two jumps in one.) Everything else is made up
        // for so slowly that nobody sees it
        let (off, owed) = (long - self.usual, self.owed + long - self.usual);
        let (off, turns) = (off / turn(self.usual), owed / turn(self.usual));
        let missed = turns > MISSED && off > 0.5 || turns < -MISSED && off < -0.5 && self.usual > 1.5 * screen;
        let dt = if missed { long + if self.owed * off < 0.0 { self.owed } else { 0.0 } } else { self.usual + owed * 0.4 * (turns * turns).min(1.0) };
        let dt = dt.clamp(0.25 * long, 0.1);
        self.owed += long - dt;
        dt
    }
}
/// Finds out how fine a picture may be so that every one of them is done in time. It gives way at once and comes back slowly: nobody
/// sees a picture that is a little softer for a second, and everybody sees one that is missing.
pub struct Finder {
    seen: [f32; 15],
    i: usize,
    /// pictures since the last change
    fresh: usize,
    /// seconds until it may be finer again
    wait: f32,
    pub scale: f32,
}
/// So many pictures are on their way before one knows how long they took.
const LATE: usize = 4;
/// Finer than this costs a lot, and nobody sees it.
const MOST: f32 = 0.84;
impl Finder {
    pub fn new() -> Finder {
        Finder { seen: [0.0; 15], i: 0, fresh: 0, wait: 0.0, scale: 0.67 }
    }
    pub fn tick(&mut self, dt: f32, ms: f32, budget: f32) -> f32 {
        self.seen[self.i % 15] = ms;
        self.i += 1;
        self.fresh += 1;
        self.wait -= dt;
        // (one that took long now and then says nothing: somebody else needed the chip for a moment. But four of them one after
        // the other are an opening that has just appeared)
        let last = (1..=4).map(|k| self.seen[(self.i + 15 - k) % 15]).fold(f32::MAX, f32::min) / budget;
        let mut l = self.seen;
        l.sort_by(f32::total_cmp);
        let part = l[9] / budget;
        let was = self.scale;
        if self.i < 20 {
        } else if self.fresh >= LATE + 4 && last > 0.90 {
            self.scale *= (0.70 / last).sqrt().max(0.75);
            self.wait = 1.2;
        } else if self.fresh >= LATE + 15 && part > 0.80 {
            self.scale *= (0.70 / part).sqrt().max(0.75);
            self.wait = 1.2;
        } else if self.fresh >= LATE + 15 && self.wait <= 0.0 && part < 0.58 && part > 0.0 {
            self.scale *= (0.68 / part).sqrt().min(1.04);
            self.wait = 0.6;
        }
        self.scale = self.scale.clamp(0.40, MOST);
        if self.scale != was {
            self.fresh = 0;
        }
        self.scale
    }
}
/// When, milliseconds: since the last one, processor, graphics, allowed, stood for; the steps, how fine, where.
type One = (f32, [f32; 5], [f32; crate::gfx::STEPS.len()], f32, &'static str);
/// What there is to be said about how it ran.
#[derive(Default)]
pub struct Log {
    all: Vec<One>,
    recent: [f32; 32],
    i: usize,
}
impl Log {
    pub fn add(&mut self, t: f32, (real, dt): (f32, f32), cpu: f32, gpu: f32, steps: [f32; crate::gfx::STEPS.len()], budget: f32, scale: f32, place: &'static str) {
        self.recent[self.i % 32] = real;
        self.i += 1;
        if cfg!(feature = "lab") && self.all.len() < 1_000_000 {
            self.all.push((t, [real * 1000.0, cpu, gpu, budget, dt * 1000.0], steps, scale, place));
        }
    }
    /// Pictures per second.
    pub fn rate(&self) -> f32 {
        32.0 / self.recent.iter().sum::<f32>().max(1e-4)
    }
    pub fn tell(&self) {
        // (what went by before each picture, and what it stood for, in ms: to try out other clocks on)
        if let Some(f) = crate::args::arg("--between") {
            _ = std::fs::write(f, self.all.iter().map(|a| format!("{} {}\n", a.1[0], a.1[4])).collect::<String>());
        }
        // (whose fault: what the chip has to do for the place, for what one sees through an opening, for calm and light is its own. The first and the last
        // step are where it waits as soon as another program wants the chip, too)
        let whose = |l: &[&One], i: usize| {
            let near = &l[i.saturating_sub(1)..(i + 6).min(l.len())];
            if near.iter().any(|a| a.2[1..a.2.len() - 1].iter().sum::<f32>() > a.1[3] * 0.9) { 0 } else if near[..2].iter().any(|a| a.1[1] > a.1[3] * 0.5) { 1 } else { 2 }
        };
        // (the first moments, in which everything begins, are looked at on their own: that is when somebody looks for the first time)
        let first: Vec<_> = self.all.iter().take_while(|a| a.0 <= 1.5).collect();
        let slow: Vec<_> = (0..first.len()).filter(|i| first[*i].1[0] > first[*i].1[3] * 1.5).map(|i| (i, whose(&first, i))).collect();
        println!("the first {} pictures: {} of them late: {:?} (too much in them, the processor, another program)", first.len(), slow.len(), [0, 1, 2].map(|w| slow.iter().filter(|s| s.1 == w).count()));
        for (i, _) in slow.iter().filter(|_| crate::args::flag("--first")) {
            let near = &first[i.saturating_sub(1)..(i + 6).min(first.len())];
            println!("   no. {i} at {:.2} s: {:.1} ms, processor {:.1}, graphics {:.1?}  worst {:.2?}", first[*i].0, first[*i].1[0], first[*i].1[1], near.iter().map(|a| a.1[2]).collect::<Vec<_>>(), near.iter().max_by(|a, b| a.1[2].total_cmp(&b.1[2])).unwrap().2);
        }
        let l: Vec<_> = self.all.iter().filter(|a| a.0 > 1.5).collect();
        if l.len() < 100 {
            return;
        }
        let sorted = |k: usize| {
            let mut v: Vec<f32> = l.iter().map(|a| a.1[k]).collect();
            v.sort_by(f32::total_cmp);
            v
        };
        let at = |v: &Vec<f32>, p: f32| v[((v.len() - 1) as f32 * p) as usize];
        let sum = |k: usize| l.iter().map(|a| a.1[k] as f64).sum::<f64>();
        println!("{} pictures. In here {:+.0} ms more went by than outside, in {:.0} s", l.len(), sum(4) - sum(0), sum(0) / 1000.0);
        for (k, n) in ["between", "processor", "graphics"].iter().enumerate() {
            let v = sorted(k);
            println!("{n:>10}: half {:.2}  99% {:.2}  99.9% {:.2}  worst {:.2} ms", at(&v, 0.5), at(&v, 0.99), at(&v, 0.999), at(&v, 1.0));
        }
        let b = l[0].1[3];
        // (does anything lurch?)
        let far = (1..l.len() - 1).map(|i| (l[i].1[4] / l[i - 1..i + 2].iter().map(|a| a.1[0]).fold(b, f32::max), i)).max_by(|x, y| x.0.total_cmp(&y.0)).unwrap_or_default();
        println!("the longest step, against the longest time that went by around it: {:.2} times, at {:.2} s", far.0, l[far.1].0);
        println!("   what went by and what they stood for: {}", l[far.1.saturating_sub(12)..(far.1 + 8).min(l.len())].iter().map(|a| format!("{:.1}/{:.1}", a.1[0], a.1[4])).collect::<Vec<_>>().join("  "));
        let late: Vec<_> = (0..l.len()).filter(|i| l[*i].1[0] > b * 1.5).collect();
        let of = |w: usize| late.iter().filter(|i| whose(&l, **i) == w).count();
        println!("{} of them late (more than {:.1} ms after the last one): {} had too much in them, {} waited for the processor, {} for another program", late.len(), b * 1.5, of(0), of(1), of(2));
        let own: Vec<_> = late.iter().copied().filter(|i| whose(&l, *i) == 0).collect();
        println!("   too much in them at: {}", own.iter().take(40).map(|i| format!("{:.2} s {} {:.1}", l[*i].0, l[*i].4, l[*i].1[0])).collect::<Vec<_>>().join(",  "));
        for i in late.iter().take(24) {
            // (what the chip had to do for a picture is only known a few pictures later)
            let (a, near) = (l[*i], &l[i.saturating_sub(1)..(i + 6).min(l.len())]);
            let worst = near.iter().max_by(|a, b| a.1[2].total_cmp(&b.1[2])).unwrap();
            println!("   at {:7.2} s: {:.1} ms, processor {:.1}, graphics {:.1?}  worst {:.2?}  at {:.0}%  {}", a.0, a.1[0], a.1[1], near.iter().map(|a| a.1[2]).collect::<Vec<_>>(), worst.2, a.3 * 100.0, a.4);
        }
        let mut slow: Vec<_> = l.iter().filter(|a| a.1[1] > 0.7).collect();
        slow.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]));
        println!("where the processor had the most to do: {}", slow.iter().take(16).map(|a| format!("{:.2} s: {:.1} ms", a.0, a.1[1])).collect::<Vec<_>>().join(",  "));
        // ---- the same, place by place
        println!("{:>8} {:>7} {:>5}  {:>13}  {:>13}  {:>16}  the steps, half of the time below", "", "from", "late", "between 99%", "graphics 50/99%", "sharpness low/50%");
        let mut i = 0;
        while i < l.len() {
            let n = l[i..].iter().take_while(|a| a.4 == l[i].4).count();
            let part = &l[i..i + n];
            let of = |f: &dyn Fn(&&One) -> f32, p: f32| {
                let mut v: Vec<f32> = part.iter().map(f).collect();
                v.sort_by(f32::total_cmp);
                at(&v, p)
            };
            let steps: Vec<String> = (0..crate::gfx::STEPS.len()).map(|k| format!("{} {:.2}", crate::gfx::STEPS[k], of(&|a| a.2[k], 0.5))).collect();
            println!("{:>8} {:7.1} {:5}  {:13.2}  {:6.2} {:6.2}  {:7.0}% {:7.0}%  {}", part[0].4, part[0].0, part.iter().filter(|a| a.1[0] > b * 1.5).count(), of(&|a| a.1[0], 0.99), of(&|a| a.1[2], 0.5), of(&|a| a.1[2], 0.99), of(&|a| a.3, 0.0) * 100.0, of(&|a| a.3, 0.5) * 100.0, steps.join("  "));
            i += n;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Pictures that belong to turns of a screen: how many turns until each one, and by which part of a turn it is woken up too late.
    /// How far the steps are from what they should be, in turns: at the most, and how many of a hundred by more than a quarter. And how
    /// much time is lost in the end, in seconds.
    fn on_the_screen(says: f32, does: f64, n: usize, of: impl Fn(usize) -> (f64, f64)) -> (f64, f64, f64) {
        let (mut s, mut before, mut at, mut worst, mut wrong, mut lost) = (Steady::new(), 0.0, 0.0, 0.0f64, 0.0, 0.0);
        for i in 0..n {
            let (turns, late) = of(i);
            at += turns;
            let d = s.even((at + late - before) / does, says) * does;
            lost += d - (at + late - before);
            before = at + late;
            if i > 300 {
                worst = worst.max((d - turns).abs());
                wrong += if (d - turns).abs() > 0.25 { 100.0 / (n - 301) as f64 } else { 0.0 };
            }
        }
        (worst, wrong, lost.abs() / does)
    }
    /// Somewhere between 0 and 1, and it looks like chance.
    fn any(i: usize) -> f64 {
        let x = (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        ((x ^ (x >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9) >> 40) as f64 / (1u64 << 24) as f64
    }
    const SCREENS: [(f32, f64); 6] = [(240.0, 239.96), (144.0, 143.98), (60.0, 60.0), (59.0, 59.94), (29.0, 29.97), (24.0, 23.976)];
    #[test]
    fn time_is_even_and_none_is_lost() {
        for (says, does) in SCREENS {
            // woken up a little late, now more, now less
            let (worst, _, lost) = on_the_screen(says, does, 5000, |i| (1.0, 0.1 * any(i)));
            assert!(worst < 0.02 && lost < 0.02, "{says}: {worst} {lost}");
            // now and then much later, but the next one is on time again: on the screen nothing of that is seen
            for late in [0.2, 0.3, 0.4, 0.5, 0.6, 0.7] {
                let (worst, _, lost) = on_the_screen(says, does, 5000, |i| (1.0, if i % 40 == 7 { late } else { 0.05 * any(i) }));
                assert!(worst < 0.1 && lost < 0.02, "{says} {late}: {worst} {lost}");
            }
            // another program wakes us up too late again and again, or one time in five, whenever it likes. And so where a picture takes two
            // or three turns
            for turns in [1.0, 2.0, 3.0] {
                // (more than a tenth of a second is never counted)
                if (turns + 0.75) / does > 0.1 {
                    continue;
                }
                for (late, every) in [(0.3, 2), (0.45, 2), (0.6, 2), (0.4, 3), (0.6, 3), (0.48, 4), (0.6, 5), (0.71, 6)] {
                    let (worst, _, lost) = on_the_screen(says, does, 5000, |i| (turns, if i % every == 0 { late } else { 0.02 * any(i) }));
                    assert!(worst < 0.06 && lost < 0.02, "{says} {turns}, {late} of {every}: {worst} {lost}");
                }
                let (worst, _, lost) = on_the_screen(says, does, 5000, |i| (turns, if any(i) < 0.2 { 0.25 + 0.4 * any(i * 31 + 5) } else { 0.02 * any(i) }));
                assert!(worst < 0.1 && lost < 0.03, "{says} {turns}, one in five: {worst} {lost}");
            }
            // two one after the other, the second one later still
            for late in [&[0.15, 0.3, 0.0][..], &[0.16, 0.32, 0.03, 0.04], &[0.15, 0.3, 0.0, 0.0, 0.0], &[0.5, 0.5, 0.0], &[0.42, 0.27, 0.12, 0.0, 0.0, 0.0, 0.0, 0.52]] {
                let (worst, _, lost) = on_the_screen(says, does, 5000, |i| (1.0, late[i % late.len()]));
                assert!(worst < 0.07 && lost < 0.02, "{says} {late:?}: {worst} {lost}");
            }
            // one is left out, or one too many is there, and all of that also when the chip only manages every second or third turn
            for usual in [1.0f64, 2.0, 3.0] {
                for other in [usual - 1.0, usual + 1.0, usual + 3.0] {
                    if other > 0.0 && other.max(usual) / does < 0.09 {
                        let (worst, _, lost) = on_the_screen(says, does, 5000, |i| (if i % 40 == 7 { other } else { usual }, 0.05 * any(i)));
                        assert!(worst < 0.08 && lost < 0.02, "{says} {usual} {other}: {worst} {lost}");
                    }
                }
            }
        }
    }
    #[test]
    fn whatever_comes_again_and_again_does_not_make_it_lurch() {
        // (this is where every rule before this one failed, for four patterns out of ten: any lateness that repeats, at any pace)
        let (mut bad, mut all) = (vec![], 0);
        for k in 0..3000 {
            let r = |n: usize| any(k * 40 + n);
            let (says, does) = SCREENS[(r(0) * 3.0) as usize];
            let turns = if r(1) < 0.3 { 1.0 } else if r(1) < 0.6 { (1.0 + r(2) * 3.0).floor() } else { 0.95 + 3.0 * r(2) };
            let late: Vec<f64> = (0..1 + (r(3) * 9.0) as usize).map(|i| if r(4) < 0.5 && r(20 + i) < 0.6 { 0.0 } else { 0.6 * r(10 + i) }).collect();
            let (worst, wrong, _) = on_the_screen(says, does, 700, |i| (turns, late[i % late.len()] + 0.02 * any(i + k)));
            all += 1;
            if wrong > 0.0 {
                bad.push(format!("{says} {turns:.2} {late:.2?}: {worst:.2} {wrong:.1} %"));
            }
        }
        assert!(bad.len() * 200 < all, "{} of {all}: {bad:#?}", bad.len());
    }
    #[test]
    fn nobody_pulls_it_to_one_side() {
        // by turns too late and too early, and at first a little too slow or too fast
        for hz in [240.0f64, 144.0, 60.0] {
            for wide in [0.1, 0.14, 0.16, 0.18, 0.2, 0.24, 0.26, 0.3] {
                for other in [0.98, 0.99, 1.01, 1.02] {
                    let (mut s, t, mut worst) = (Steady::new(), other / hz, 0.0f64);
                    for i in 0..4000 {
                        let d = s.even(t * if i % 2 == 0 { 1.0 - wide } else { 1.0 + wide }, hz as f32);
                        if i > 1000 {
                            worst = worst.max((d / t - 1.0).abs());
                        }
                    }
                    assert!(worst < 0.02, "{hz} {wide} {other}: {worst}");
                }
            }
        }
    }
    #[test]
    fn a_screen_that_waits_is_followed_evenly() {
        // (and so is a chip that is too slow. Any pace at all: close to whole turns of the screen, or right between two of them)
        for hz in [240.0f32, 144.0, 60.0] {
            for slow in (0..90).map(|k| 0.9 + 0.05 * k as f64).chain([1.017, 1.17, 9.3, 12.4]) {
                // (more than a tenth of a second is never counted)
                if slow / hz as f64 > 0.095 {
                    continue;
                }
                let (mut s, mut real, mut all, mut worst) = (Steady::new(), 0.0f64, 0.0f64, 0.0f64);
                for i in 0..2000 {
                    let r = slow / hz as f64 * (1.0 + 0.01 * any(i));
                    let d = s.even(r, hz);
                    if i > 100 {
                        (real, all) = (real + r, all + d);
                        worst = worst.max((d / r - 1.0).abs());
                    }
                }
                assert!((all - real).abs() < 0.03 && worst < 0.015, "{hz} {slow}: {} {worst}", all - real);
            }
        }
    }
    #[test]
    fn a_late_picture_does_not_make_the_others_rush() {
        // one that takes four times as long: afterwards everything goes on as before
        let p = 1.0 / 240.0;
        let mut s = Steady::new();
        (0..100).for_each(|_| _ = s.even(p, 240.0));
        let mut all = s.even(17e-3, 240.0);
        assert!((all - 17e-3).abs() < 1e-6, "{all}");
        for i in 0..100 {
            let d = s.even(p, 240.0);
            assert!((d / p - 1.0).abs() < 0.001, "{i}: {}", d / p);
            all += d;
        }
        assert!((all - 17e-3 - 100.0 * p).abs() < 1e-5, "{all}");
        // another program wants the chip, again and again: time does not run away
        let (mut s, mut real, mut all) = (Steady::new(), 0.0f64, 0.0f64);
        for i in 0..4000 {
            let ms = if i % 400 < 60 { [6.9, 1.4, 16.9, 1.4, 9.7, 1.3, 15.0, 1.6, 12.4, 4.2, 4.2, 14.2, 1.5][i % 13] } else { 4.17 };
            real += ms * 1e-3;
            all += s.even(ms * 1e-3, 240.0);
            assert!((all - real).abs() < 0.02, "{i}: {}", all - real);
        }
    }
    #[test]
    fn another_pace_is_taken_over_without_a_lurch() {
        // somebody comes back to the window, or carries it to another screen, or the chip gets along again
        for (was, is, says) in [(40.0, 240.0, 240.0), (30.0, 240.0, 240.0), (30.0, 60.0, 60.0), (60.0, 240.0, 240.0), (240.0, 60.0, 60.0), (60.0, 120.0, 120.0), (240.0, 120.0, 240.0), (240.0, 185.0, 240.0), (240.0, 216.0, 240.0), (240.0, 30.0, 240.0)] {
            // (and the fifth one after that comes too late by a good half of a turn, or none does)
            for late in [0.0, 0.6] {
                let (mut s, mut lost) = (Steady::new(), 0.0f64);
                (0..500).for_each(|_| _ = s.even(1.0 / was, was as f32));
                for i in 0..300 {
                    let much = if is == 185.0 || is == 216.0 { 0.0 } else { late / says as f64 };
                    let d = s.even(1.0 / is + if i == 5 { much } else if i == 6 { -much } else { 0.0 }, says);
                    assert!((d * is - 1.0).abs() < 0.3, "{was} {is} {late} {i}: {}", d * is);
                    lost += d - 1.0 / is;
                }
                assert!(lost.abs() < 0.004, "{was} {is} {late}: {lost}");
            }
        }
        // and little by little: from 200 to 80 pictures and back, each time within some seconds, or within half a second. No picture stands
        // for much more or less than what went by
        for (hz, middle, wide, takes) in [(240.0, 140.0, 60.0, 5.0), (240.0, 140.0, 60.0, 0.5), (144.0, 90.0, 40.0, 0.7), (60.0, 45.0, 15.0, 0.5), (60.0, 45.0, 15.0, 1.5)] {
            let (mut s, mut lost, mut t) = (Steady::new(), 0.0f64, 0.0f64);
            for i in 0..6000 {
                let r = 1.0 / (middle + wide * (std::f64::consts::TAU * t / takes).cos());
                let d = s.even(r, hz);
                (lost, t) = (lost + d - r, t + r);
                assert!(lost.abs() < 0.03 && (i < 60 || (0.65..1.35).contains(&(d / r))), "{hz} {takes} {i}: {lost} {}", d / r);
            }
        }
    }
    #[test]
    fn nothing_comes_on_top_of_a_jump() {
        for hz in [240.0, 60.0, 30.0, 24.0] {
            // one that is late but has missed no turn, and right after it one for which everything stood still
            let (mut s, t) = (Steady::new(), 1.0 / hz as f64);
            (0..100).for_each(|_| _ = s.even(t, hz));
            s.even(1.7 * t, hz);
            for long in [1.7 * t, 0.09, 0.5] {
                let d = s.even(long, hz);
                assert!(d < long.min(0.1) + 1e-9, "{hz}: {long} {d}");
            }
        }
        // the window is on a faster screen now: nobody stands still because of the first one, for which that could not be known yet
        let mut s = Steady::new();
        (0..100).for_each(|_| _ = s.even(1.0 / 144.0, 144.0));
        for i in 0..100 {
            let d = s.even(1.0 / 240.0, 240.0) * 240.0;
            assert!(d > 0.8 && d < if i == 0 { 1.67 } else { 1.05 }, "{i}: {d}");
        }
    }
    #[test]
    fn whoever_is_not_held_back_goes_by_what_went_by() {
        let (mut s, mut now) = (Steady::new(), Instant::now());
        s.step(now, 60.0, false);
        for i in 0..200 {
            let ms = [2.0, 2.1, 1.9, 9.0, 2.0, 400.0][i % 6];
            now += std::time::Duration::from_secs_f64(ms * 1e-3);
            let (real, dt) = s.step(now, 60.0, false);
            assert!((real - ms as f32 * 1e-3).abs() < 1e-6 && dt == real.min(0.1), "{i}: {real} {dt}");
        }
        // and as soon as somebody does hold it back, it begins with a turn of the screen
        now += std::time::Duration::from_secs_f64(1.0 / 60.0);
        assert!((s.step(now, 60.0, true).1 * 60.0 - 1.0).abs() < 1e-3);
    }
    #[test]
    fn the_finder_settles() {
        let mut f = Finder::new();
        // a chip that needs 6 ms for all pixels, plus one: 4.2 are allowed
        let cost = |s: f32| 1.0 + 6.0 * s * s;
        let mut l = vec![];
        for i in 0..5000 {
            l.push(f.scale);
            f.tick(1.0 / 240.0, cost(f.scale) + if i % 40 == 0 { 3.0 } else { 0.0 }, 4.17);
        }
        let end = &l[2500..];
        assert!(cost(end[0]) < 4.17 * 0.81 && end.iter().all(|s| *s == end[0]), "{:?}", end[0]);
        // an opening appears, and everything costs half as much again: how many pictures take too long?
        let (mut f, mut late, mut way) = (Finder::new(), 0, std::collections::VecDeque::from(vec![2.0; LATE]));
        for i in 0..4000 {
            let ms = cost(f.scale) * if i > 3000 { 1.5 } else { 1.0 };
            late += (i > 3000 && ms > 4.17) as i32;
            way.push_back(ms);
            f.tick(1.0 / 240.0, way.pop_front().unwrap(), 4.17);
        }
        assert!(late < 12, "{late}");
        // and one for whom it is far too much
        for _ in 0..2000 {
            f.tick(1.0 / 60.0, 60.0, 16.7);
        }
        assert_eq!(f.scale, 0.40);
    }
}
