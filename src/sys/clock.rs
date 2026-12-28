//! Waiting, but precisely.
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::*;

/// This thread makes the pictures: it goes first.
pub fn urgent() {
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
}
/// This one only counts, but nothing may come before it.
pub fn first() {
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL) };
}
/// Windows deals out the graphics chip like it deals out the processor. Whoever is in here should not have to wait
/// for something that computes in the background. Works without special rights up to a certain step; the highest one that is
/// allowed is taken.
pub fn first_in_line() -> bool {
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::core::{s, w};
    unsafe {
        let _ = SetPriorityClass(GetCurrentProcess(), ABOVE_NORMAL_PRIORITY_CLASS);
        let Some(f) = LoadLibraryW(w!("gdi32.dll")).ok().and_then(|l| GetProcAddress(l, s!("D3DKMTSetProcessSchedulingPriorityClass"))) else { return false };
        let f: unsafe extern "system" fn(HANDLE, i32) -> i32 = std::mem::transmute(f);
        // 4 high, 3 above normal
        [4, 3].into_iter().any(|c| f(GetCurrentProcess(), c) >= 0)
    }
}
/// This thread does something nobody waits for.
pub fn quiet() {
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST) };
}
/// Keeps pictures at an even distance. Sleeps most of the way and spins the last bit.
pub struct Limiter {
    timer: Option<HANDLE>,
    next: Instant,
}
impl Limiter {
    pub fn new() -> Limiter {
        // finer than a millisecond since Windows 10 1803; without it, whatever there is
        let timer = unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0) }.ok();
        Limiter { timer, next: Instant::now() }
    }
    pub fn wait(&mut self, fps: f32) {
        let now = Instant::now();
        if fps < 1.0 {
            self.next = now;
            return;
        }
        let step = Duration::from_secs_f64(1.0 / fps as f64);
        self.next += step;
        // too late: start counting afresh instead of hurrying after it
        if self.next < now {
            self.next = now;
            return;
        }
        if self.next > now + step * 2 {
            self.next = now + step;
        }
        self.until(self.next);
    }
    pub fn until(&self, t: Instant) {
        loop {
            let left = t.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return;
            }
            let sleep = left.saturating_sub(Duration::from_micros(700));
            if sleep.is_zero() {
                std::hint::spin_loop();
            } else if let Some(h) = self.timer {
                let due = -(sleep.as_nanos() as i64 / 100);
                unsafe {
                    if SetWaitableTimerEx(h, &due, 0, None, None, None, 0).is_ok() {
                        WaitForSingleObject(h, 1000);
                    }
                }
            } else {
                std::thread::sleep(sleep / 2);
            }
        }
    }
}
impl Drop for Limiter {
    fn drop(&mut self) {
        if let Some(h) = self.timer {
            let _ = unsafe { CloseHandle(h) };
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_time() {
        urgent();
        let mut l = Limiter::new();
        l.wait(400.0);
        let t = Instant::now();
        let mut late: Vec<f32> = (0..200)
            .map(|_| {
                l.wait(400.0);
                Instant::now().checked_duration_since(l.next).expect("never too early").as_secs_f32()
            })
            .collect();
        // most of them: whatever else the computer is doing may delay some
        late.sort_by(f32::total_cmp);
        assert!(late[120] < 0.0003 && t.elapsed().as_secs_f32() > 0.45, "{:?} {:?}", late[120], t.elapsed());
    }
}
