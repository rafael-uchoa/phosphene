//! The turns of the screen, counted by ourselves.
//!
//! Whoever hands over a picture for the next turn of the screen is held back until it has been taken, and that is what makes
//! everything even. But many people have told their driver once and for all that no program shall ever wait. Then the pictures come
//! as fast as they can be made, the screen takes whichever is there, and what moves evenly in here does not do so on the screen.
//! Nobody says a word about it. One only notices that there are more pictures than turns, and from then on listens to the screen.
use super::clock::Limiter;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;

struct Count {
    /// how many turns there have been, and when the last one began
    n: Mutex<(u64, Instant)>,
    news: Condvar,
    /// somebody has moved the window: is it on another screen now?
    moved: AtomicBool,
    end: AtomicBool,
}
impl Count {
    fn new() -> Count {
        // (as if the last turn had been long ago)
        let ago = Instant::now().checked_sub(Duration::from_secs(1)).unwrap_or_else(Instant::now);
        Count { n: Mutex::new((0, ago)), news: Condvar::new(), moved: AtomicBool::new(false), end: AtomicBool::new(false) }
    }
    fn one_more(&self) {
        let mut n = self.n.lock().unwrap_or_else(|e| e.into_inner());
        *n = (n.0 + 1, Instant::now());
        drop(n);
        self.news.notify_one();
    }
}
pub struct Turns {
    hwnd: isize,
    /// so many more pictures than turns there have been lately
    ahead: f32,
    own: Option<(Arc<Count>, JoinHandle<()>)>,
    /// the turn in which the last picture was begun
    last: u64,
}
impl Turns {
    pub fn new(hwnd: HWND) -> Turns {
        Turns { hwnd: hwnd.0 as isize, ahead: 0.0, own: None, last: 0 }
    }
    /// Until so long after the beginning of the next turn, and never twice in the same one. Where the driver sees to that nothing
    /// happens here.
    pub fn wait(&mut self, limit: &mut Limiter, late: f32, hz: f32) {
        let Some((c, _)) = &self.own else { return };
        // whoever has not counted for so long has not begun yet, or the screen is asleep
        let silent = Duration::from_secs_f32((3.0 / hz).max(0.02));
        let mut n = c.n.lock().unwrap_or_else(|e| e.into_inner());
        while n.0 <= self.last {
            let left = silent.saturating_sub(n.1.elapsed());
            if left.is_zero() {
                // (when the computer was very busy it once took three seconds until somebody counted, and every picture waited in vain. As
                // long as that lasts it goes by the clock)
                drop(n);
                limit.wait(hz);
                return;
            }
            n = c.news.wait_timeout(n, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        self.last = n.0;
        let at = n.1 + Duration::from_secs_f32(late);
        drop(n);
        // (exactly then: a mere sleep is off by half a millisecond, and one picture in twenty got to the screen at the wrong turn)
        limit.until(at);
    }
    /// Has it come to that?
    pub fn own(&self) -> bool {
        self.own.is_some()
    }
    /// Another screen, perhaps with other turns: whatever was counted until now is worth nothing.
    pub fn moved(&mut self) {
        self.ahead = 0.0;
        if let Some((c, _)) = &self.own {
            c.moved.store(true, Relaxed);
        }
    }
    /// A picture has been begun, so many seconds after the last one.
    pub fn saw(&mut self, real: f32, hz: f32) {
        // (a little less than one turn per picture, because the screens themselves only roughly say how fast they are)
        self.ahead = (self.ahead + 0.95 - real * hz).max(0.0);
        if self.ahead > 6.0 && self.own.is_none() {
            if cfg!(feature = "lab") {
                println!("the driver does not wait for the screen: from now on we do it ourselves");
            }
            let c = Arc::new(Count::new());
            let (there, h) = (c.clone(), self.hwnd);
            self.own = std::thread::Builder::new().name("turns".into()).spawn(move || count(&there, HWND(h as _))).ok().map(|t| (c, t));
        }
    }
}
impl Drop for Turns {
    fn drop(&mut self) {
        if let Some((c, t)) = self.own.take() {
            c.end.store(true, Relaxed);
            // (it hears of that with the next turn. If there is none, nobody shall have to wait for it when they want to leave)
            let from = Instant::now();
            while !t.is_finished() && from.elapsed().as_millis() < 60 {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}
fn screen(m: HMONITOR) -> Option<IDXGIOutput> {
    unsafe {
        let f: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        // (in some notebooks the screen hangs on another graphics chip than the one that does the work)
        (0..).map_while(|i| f.EnumAdapters1(i).ok()).flat_map(|a| (0..).map_while(move |i| a.EnumOutputs(i).ok())).find(|o| o.GetDesc().is_ok_and(|d| d.Monitor == m))
    }
}
fn count(c: &Count, hwnd: HWND) {
    super::clock::first();
    let (mut out, mut on, mut ok, mut soon) = (None::<IDXGIOutput>, HMONITOR::default(), false, 0);
    #[cfg(feature = "lab")]
    let born = Instant::now();
    for i in 0u64.. {
        if c.end.load(Relaxed) {
            return;
        }
        // (and now and then without being asked: a screen that was asleep may be awake again)
        if c.moved.swap(false, Relaxed) || i % 128 == 0 {
            let m = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
            if !ok || soon > 3 || m != on {
                (out, on) = (screen(m), m);
            }
        }
        let t = Instant::now();
        ok = out.as_ref().is_some_and(|o| unsafe { o.WaitForVBlank() }.is_ok());
        // a screen that is asleep does not turn, and nobody waits for it: then the pictures come roughly as fast as they would
        soon = if t.elapsed().as_micros() < 200 { soon + 1 } else { 0 };
        if !ok || soon > 3 {
            std::thread::sleep(Duration::from_millis(8));
        }
        c.one_more();
        #[cfg(feature = "lab")]
        if i == 0 {
            println!("whoever counts the turns has begun after {:.0} ms", born.elapsed().as_secs_f32() * 1000.0);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nobody_waits_in_vain() {
        // whoever should count does not: 40 pictures on a screen with 200 turns a second still take a fifth of one
        let c = Arc::new(Count::new());
        let mut t = Turns::new(HWND::default());
        t.own = Some((c.clone(), std::thread::spawn(|| ())));
        let mut limit = Limiter::new();
        let took = |t: &mut Turns, limit: &mut Limiter, n: usize| {
            let from = Instant::now();
            (0..n).for_each(|_| t.wait(limit, 0.0, 200.0));
            from.elapsed().as_secs_f32()
        };
        let d = took(&mut t, &mut limit, 40);
        assert!((0.15..0.5).contains(&d), "{d}");
        // then somebody begins, and from then on that is what counts. (Every tenth of a second is too seldom, every 5 ms is what the clock
        // does: something in between, so that one can tell)
        let far = c.clone();
        let it = std::thread::spawn(move || {
            super::super::clock::urgent();
            let l = Limiter::new();
            let from = Instant::now();
            (1..14).for_each(|k| {
                l.until(from + Duration::from_millis(k * 12));
                far.one_more();
            })
        });
        while c.n.lock().unwrap().0 == 0 {
            std::thread::sleep(Duration::from_millis(1));
        }
        let d = took(&mut t, &mut limit, 10);
        assert!((0.09..0.3).contains(&d), "{d}");
        // and stops again: that costs one short moment, and not one for every picture
        it.join().unwrap();
        let d = took(&mut t, &mut limit, 40);
        assert!((0.15..0.6).contains(&d), "{d}");
    }
    #[test]
    fn only_whoever_is_not_held_back_counts() {
        // held back, but not very evenly, by a screen that is a little faster than it says; now and then a picture is late, and
        // the next ones, for which there is room by now, come one right after the other
        let mut t = Turns::new(HWND::default());
        for i in 0..20_000 {
            let turns = match i % 50 {
                0 => 3.6,
                1 | 2 => 0.2,
                _ => 0.985 + 0.2 * ((i * 7919 % 13) as f32 / 12.0 - 0.5),
            };
            t.saw(turns / 60.0, 60.0);
            assert!(!t.own(), "{i}");
        }
        // and nobody does: even if it is not much faster than the screen, it does not take long to find out
        for part in [0.3, 0.6, 0.9] {
            let mut t = Turns::new(HWND::default());
            let n = (1..1000).find(|_| {
                t.saw(part / 60.0, 60.0);
                t.own()
            });
            assert!(n.is_some_and(|n| n < 150), "{part}: {n:?}");
        }
    }
}
