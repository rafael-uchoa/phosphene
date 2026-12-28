//! The way to the loudspeakers: Windows' own mixer, woken by the device.
use super::dsp::{BLOCK, RATE};
use super::{Desk, Link};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::System::Threading::{AvSetMmThreadCharacteristicsW, CreateEventW, GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL, WaitForSingleObject};
use windows::core::{Error, Result, w};

/// Numbers that are nearly nothing make a processor slow. They may as well be nothing.
#[allow(deprecated)]
pub fn no_dust() {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
        _mm_setcsr(_mm_getcsr() | 0x8040);
    }
}
/// The music's thread. It plays on without a device, so that it goes on when one comes back.
pub fn work(link: Arc<Link>, mut desk: Desk) {
    no_dust();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mut task = 0;
        if AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task).is_err() {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        }
    }
    // how much is kept ready, in units of 100 ns
    let mut spare = 300_000i64;
    let mut lives = 20;
    while !link.quit.load(Relaxed) && lives > 0 {
        let round = catch_unwind(AssertUnwindSafe(|| {
            // SAFETY: COM is ready on this thread
            let fine = unsafe { Device::open(&link, spare).and_then(|d| d.play(&link, &mut desk, &mut spare)) }.is_ok();
            if !fine {
                idle(&link, &mut desk);
            }
        }));
        if round.is_err() {
            // some sound has broken it. A moment of silence is better than a night of it
            lives -= 1;
            desk = desk.again();
            std::thread::sleep(Duration::from_millis(200));
        }
    }
    unsafe { CoUninitialize() };
}
/// Looks once a second which output Windows prefers. That can take milliseconds, and the music has only a few in hand.
pub fn watch(link: Arc<Link>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mut list: Option<IMMDeviceEnumerator> = None;
        while !link.quit.load(Relaxed) {
            if list.is_none() {
                list = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok();
            }
            match list.as_ref().map(|l| favourite(l)) {
                Some(Ok((_, id))) => link.want.store(id, Relaxed),
                // no output at all, or Windows' sound service starts again: a new list next time
                _ => list = None,
            }
            for _ in 0..20 {
                if !link.quit.load(Relaxed) {
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        }
        drop(list);
        CoUninitialize();
    }
}
/// A second without a device.
fn idle(link: &Link, desk: &mut Desk) {
    let (from, mut done) = (Instant::now(), 0u64);
    let mut b = [0.0f32; BLOCK * 2];
    let mut cues = Vec::with_capacity(64);
    while !link.quit.load(Relaxed) && done < RATE as u64 {
        link.read(desk, &mut cues);
        while done < (from.elapsed().as_secs_f32() * RATE) as u64 {
            desk.render(&mut b);
            done += BLOCK as u64;
        }
        link.tell(desk);
        std::thread::sleep(Duration::from_millis(8));
    }
}
/// A bell that is taken away when nobody listens to it any more.
struct Event(HANDLE);
impl Drop for Event {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}
struct Device {
    client: IAudioClient,
    to: IAudioRenderClient,
    event: Event,
    room: u32,
    id: u64,
}
impl Drop for Device {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}
/// The output Windows prefers right now, and a number made from its name.
unsafe fn favourite(list: &IMMDeviceEnumerator) -> Result<(IMMDevice, u64)> {
    unsafe {
        let d = list.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let p = d.GetId()?;
        let id = p.as_wide().iter().fold(0xcbf29ce484222325u64, |h, c| (h ^ *c as u64).wrapping_mul(0x100000001b3));
        CoTaskMemFree(Some(p.0 as *const _));
        Ok((d, id))
    }
}
impl Device {
    unsafe fn open(link: &Link, spare: i64) -> Result<Device> {
        unsafe {
            let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let (d, id) = favourite(&list)?;
            link.want.store(id, Relaxed);
            let client: IAudioClient = d.Activate(CLSCTX_ALL, None)?;
            // float stereo; Windows makes of it whatever the device wants
            let f = WAVEFORMATEX { wFormatTag: 3, nChannels: 2, nSamplesPerSec: RATE as u32, nAvgBytesPerSec: RATE as u32 * 8, nBlockAlign: 8, wBitsPerSample: 32, cbSize: 0 };
            let flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, spare, 0, &f, None)?;
            let room = client.GetBufferSize()?;
            let to = client.GetService()?;
            let event = Event(CreateEventW(None, false, false, None)?);
            client.SetEventHandle(event.0)?;
            Ok(Device { client, to, event, room, id })
        }
    }
    /// Until the game ends or another output is preferred (Ok), or until it fails (Err).
    unsafe fn play(self, link: &Link, desk: &mut Desk, spare: &mut i64) -> Result<()> {
        unsafe {
            let mut two: Vec<f32> = Vec::with_capacity((self.room as usize + BLOCK) * 2);
            let mut b = [0.0f32; BLOCK * 2];
            let mut cues = Vec::with_capacity(64);
            let (mut running, mut late, mut dry, mut fade) = (false, 0, 0.0f32, 0.0f32);
            let (mut look, mut busy, mut made) = (Instant::now(), 0.0f32, 0u32);
            let mut closing = 1.0f32;
            loop {
                let full = self.client.GetCurrentPadding()?;
                if running && full == 0 {
                    link.gaps.fetch_add(1, Relaxed);
                    dry += 1.0;
                    if dry > 4.0 && *spare < 1_200_000 {
                        // it crackles: rather a little later than in pieces
                        *spare = *spare * 8 / 5;
                        return Ok(());
                    }
                }
                let n = self.room.saturating_sub(full) as usize;
                if n > 0 {
                    let p = self.to.GetBuffer(n as u32)? as *mut f32;
                    let t = Instant::now();
                    let quit = link.quit.load(Relaxed);
                    while two.len() < n * 2 {
                        link.read(desk, &mut cues);
                        desk.render(&mut b);
                        two.extend_from_slice(&b);
                    }
                    link.tell(desk);
                    // SAFETY: Windows lends us n frames of two floats
                    let to = std::slice::from_raw_parts_mut(p, n * 2);
                    for (o, i) in to.chunks_exact_mut(2).zip(two.chunks_exact(2)) {
                        let g = fade * closing;
                        (o[0], o[1]) = (i[0] * g, i[1] * g);
                        // it comes in softly, and it goes softly
                        fade = (fade + 1.0 / 2400.0).min(1.0);
                        if quit {
                            closing = (closing - 1.0 / 9600.0).max(0.0);
                        }
                    }
                    two.drain(..n * 2);
                    busy += t.elapsed().as_secs_f32();
                    made += n as u32;
                    self.to.ReleaseBuffer(n as u32, 0)?;
                }
                if !running {
                    running = true;
                    self.client.Start()?;
                }
                if closing <= 0.0 {
                    std::thread::sleep(Duration::from_millis(40));
                    return Ok(());
                }
                if WaitForSingleObject(self.event.0, 100) == WAIT_OBJECT_0 {
                    late = 0;
                } else {
                    late += 1;
                    if late > 10 {
                        return Err(Error::empty());
                    }
                }
                if look.elapsed().as_secs_f32() > 1.0 {
                    look = Instant::now();
                    dry = (dry - 0.15).max(0.0);
                    link.load.store((busy / (made as f32 / RATE).max(1e-3) * 1e5) as u32, Relaxed);
                    (busy, made) = (0.0, 0);
                }
                // somebody has put on the headphones
                if link.want.load(Relaxed) != self.id && link.want.load(Relaxed) != 0 {
                    return Ok(());
                }
            }
        }
    }
}
