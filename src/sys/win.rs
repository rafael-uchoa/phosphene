//! The window, and what hands do to it. Mouse and keyboard are read raw and in the order things happened: a click knows
//! exactly where the mouse was at that moment, even if a thousand movements came in during the same picture.
//!
//! All of this lives on a thread of its own. Asking Windows whether there is anything new takes no time at all, except when it
//! takes twenty milliseconds, because somebody else in the system holds a lock. That was measured, and that was the stutter
//! nobody could explain. Whoever makes the pictures only looks into a list now, and never waits for Windows.
use std::cell::{Cell, RefCell};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;
use std::time::Instant;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Console::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::*;
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentThreadId, WaitForSingleObject};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

/// Mouse buttons are keys too: these are their numbers. Below 512: scan codes, the grey ones plus 256.
pub const LEFT: u16 = 512;
pub const RIGHT: u16 = 513;
pub const MIDDLE: u16 = 514;
pub const SIDE1: u16 = 515;
pub const SIDE2: u16 = 516;
pub const WHEEL_UP: u16 = 517;
pub const WHEEL_DOWN: u16 = 518;
pub const KEYS: usize = 520;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// what the mouse did, in its own counts
    Turn(i32, i32),
    /// key or button, goes down or comes up
    Key(u16, bool),
    /// left button on a menu: the pointer's own events, which stop at the edge of the window
    Point(bool),
    Wheel(f32),
    Char(char),
    Focus(bool),
    /// Alt and Enter
    Full,
    /// another screen, or the same one with other settings
    Screen,
}
// ---- what both threads know
/// Everything that happened and has not been looked at.
static NEWS: Mutex<Vec<Ev>> = Mutex::new(vec![]);
/// two numbers in one: size of the picture, place of the pointer
static SIZE: AtomicU64 = AtomicU64::new(0);
static AT: AtomicU64 = AtomicU64::new(0);
static HERTZ: AtomicU32 = AtomicU32::new(60);
static CLOSE: AtomicBool = AtomicBool::new(false);
/// is the pointer fenced in at the moment
static HELD: AtomicBool = AtomicBool::new(false);
static OVER: AtomicBool = AtomicBool::new(false);
/// the graphics card has not shown anything yet
static BY_HAND: AtomicBool = AtomicBool::new(true);
fn two(a: i32, b: i32) -> u64 {
    (a as u32 as u64) << 32 | b as u32 as u64
}
fn one(x: u64) -> (i32, i32) {
    ((x >> 32) as i32, x as i32)
}
fn news() -> std::sync::MutexGuard<'static, Vec<Ev>> {
    NEWS.lock().unwrap_or_else(|e| e.into_inner())
}
/// Neighbours add up: an 8000 Hz mouse makes no more work than any other.
fn add(q: &mut Vec<Ev>, e: Ev) {
    match (q.last_mut(), e) {
        (Some(Ev::Turn(a, b)), Ev::Turn(x, y)) => (*a, *b) = (*a + x, *b + y),
        (Some(Ev::Screen), Ev::Screen) => {}
        _ => q.push(e),
    }
}
// ---- what only the window's own thread knows
thread_local! {
    static Q: RefCell<Vec<Ev>> = const { RefCell::new(vec![]) };
    static HIDE: Cell<bool> = const { Cell::new(false) };
    static GHOST: Cell<bool> = const { Cell::new(false) };
    /// moved, or on another screen: look at it again
    static MOVED: Cell<bool> = const { Cell::new(false) };
}
fn put(m: Ev) {
    Q.with_borrow_mut(|q| q.push(m));
}
/// Pictures made without the graphics card, for as long as it has nothing to show.
pub trait Paint: Send {
    /// The next one for the middle of a window this big: how wide and high it is, and its pixels. None: there are no more.
    fn paint(&mut self, dt: f32, size: (i32, i32)) -> Option<(i32, &[u32])>;
}
/// What the game wants from the window.
enum Job {
    Show(Box<dyn Paint>),
    Fill(bool),
    Toss(Toss),
    Grab(bool),
    Bye,
}
/// The window as the game sees it.
pub struct Win {
    pub hwnd: HWND,
    pub full: bool,
    pub focus: bool,
    held: bool,
    ghost: bool,
    jobs: Sender<Job>,
    thread: Option<JoinHandle<()>>,
    id: u32,
}
/// The window itself.
struct Own {
    hwnd: HWND,
    full: bool,
    focus: bool,
    held: bool,
    old: RECT,
    /// for tests: exists, but nobody gets to see it
    ghost: bool,
    /// for tests: touches neither the mouse nor anything else that belongs to whoever sits in front of the computer
    tame: bool,
    raw: Vec<u64>,
    last: Option<(i32, i32)>,
    /// what is painted by hand, and since when the last one has been there
    hand: Option<(Box<dyn Paint>, Instant)>,
}
const NORMAL: WINDOW_STYLE = WS_OVERLAPPEDWINDOW;
/// Before any window exists: real pixels instead of a blown-up picture.
pub fn sharp() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
fn open() {
    if HELD.swap(false, Relaxed) {
        unsafe {
            let _ = ClipCursor(None);
        }
    }
}
/// Shift makes one faster. Pressed five times in a row, Windows would ask whether the keyboard should help and take the game's
/// focus away. While somebody plays the question waits, unless that help is really in use. Nothing of this is stored: it is
/// back to normal when the window loses its focus or closes.
fn calm(on: bool) {
    /// what was set before, plus one; 0: nothing was changed
    static OLD: AtomicU32 = AtomicU32::new(0);
    const ASKS: u32 = 4 | 8;
    let old = if on { OLD.load(Relaxed) } else { OLD.swap(0, Relaxed) };
    if on != (old == 0) || (on && OVER.load(Relaxed)) {
        return;
    }
    let mut k = [8u32, 0];
    let go = |a: SYSTEM_PARAMETERS_INFO_ACTION, k: &mut [u32; 2]| unsafe { SystemParametersInfoW(a, 8, Some(k.as_mut_ptr() as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) }.is_ok();
    if !go(SPI_GETSTICKYKEYS, &mut k) {
        return;
    }
    if on {
        if k[1] & 1 != 0 || k[1] & ASKS == 0 {
            return;
        }
        OLD.store(k[1] + 1, Relaxed);
        k[1] &= !ASKS;
    } else {
        k[1] |= (old - 1) & ASKS;
    }
    go(SPI_SETSTICKYKEYS, &mut k);
}
/// Gives everything back, from wherever: also when the game breaks.
pub fn free() {
    OVER.store(true, Relaxed);
    open();
    calm(false);
}
/// Writes into the console it was started from, if there is one. Output that already goes somewhere stays there.
pub fn console() {
    unsafe {
        let none = GetStdHandle(STD_OUTPUT_HANDLE).map_or(true, |h| h.is_invalid() || h.0.is_null());
        if none {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}
/// Is the game running already? Then that one comes to the front, and there need not be a second one: both would write into the
/// same book.
pub fn twice() -> bool {
    unsafe {
        // (nobody closes it: Windows does, when this program ends)
        let Ok(one) = CreateMutexW(None, true, w!("Phosphene, the only one")) else { return false };
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return false;
        }
        // (the other one may only just have begun and have no window yet, or be about to end)
        for _ in 0..60 {
            if let Ok(h) = FindWindowW(w!("Phosphene"), PCWSTR::null()) {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
                return true;
            }
            if WaitForSingleObject(one, 50) != WAIT_TIMEOUT {
                return false;
            }
        }
        false
    }
}
/// A box with bad news.
pub fn tell(s: &str) {
    let w: Vec<u16> = s.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(None, PCWSTR(w.as_ptr()), w!("Phosphene"), MB_OK | MB_ICONERROR);
    }
}
/// For tests: puts the pointer of a hidden window somewhere.
pub fn ghost_point(x: i32, y: i32) {
    AT.store(two(x, y), Relaxed);
}
static NAMES: std::sync::Mutex<Vec<(u16, String)>> = std::sync::Mutex::new(vec![]);
/// What is written on a key.
pub fn key_name(k: u16) -> String {
    match k {
        LEFT => "Left mouse".into(),
        RIGHT => "Right mouse".into(),
        MIDDLE => "Middle mouse".into(),
        SIDE1 => "Mouse 4".into(),
        SIDE2 => "Mouse 5".into(),
        WHEEL_UP => "Wheel up".into(),
        WHEEL_DOWN => "Wheel down".into(),
        0 => "-".into(),
        _ => {
            // Windows is asked once per key: a question can take a millisecond while somebody moves a mouse
            let mut l = NAMES.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(n) = l.iter().find(|n| n.0 == k) {
                return n.1.clone();
            }
            let mut b = [0u16; 40];
            let q = (k as i32 & 0xFF) << 16 | (k as i32 >> 8 & 1) << 24;
            let n = unsafe { GetKeyNameTextW(q, &mut b) };
            let n = if n > 0 { String::from_utf16_lossy(&b[..n as usize]) } else { format!("Key {k}") };
            l.push((k, n.clone()));
            n
        }
    }
}
pub enum Toss {
    Down,
    Up,
    Size(i32, i32),
}
impl Win {
    pub fn new(full: bool, ghost: bool) -> Result<Win> {
        let (jobs, list) = channel();
        let (say, made) = channel();
        let thread = std::thread::Builder::new().name("window".into()).spawn(move || {
            super::clock::urgent();
            let own = Own::new(full, ghost);
            let id = unsafe { GetCurrentThreadId() };
            match own {
                Ok(mut w) => {
                    let _ = say.send(Ok((w.hwnd.0 as isize, id, w.full, w.ghost)));
                    w.live(list);
                }
                Err(e) => {
                    let _ = say.send(Err(e));
                }
            }
        });
        let thread = thread.map_err(|_| Error::from_hresult(E_FAIL))?;
        let (h, id, full, ghost) = made.recv().map_err(|_| Error::from_hresult(E_FAIL))??;
        Ok(Win { hwnd: HWND(h as _), full, focus: false, held: false, ghost, jobs, thread: Some(thread), id })
    }
    fn ask(&self, j: Job) {
        let _ = self.jobs.send(j);
        // it may be asleep
        let _ = unsafe { PostThreadMessageW(self.id, WM_APP, WPARAM(0), LPARAM(0)) };
    }
    /// Opens at once, with something in it that needs no graphics card.
    pub fn show(&mut self, p: Box<dyn Paint>) {
        self.ask(Job::Show(p));
    }
    /// Is that still what one sees?
    pub fn by_hand(&self) -> bool {
        BY_HAND.load(Relaxed)
    }
    /// Somebody does not want to go on.
    pub fn closed(&self) -> bool {
        CLOSE.load(Relaxed)
    }
    pub fn size(&self) -> (u32, u32) {
        let s = one(SIZE.load(Relaxed));
        (s.0 as u32, s.1 as u32)
    }
    /// Where the pointer is, in pixels of the picture.
    pub fn pointer(&self) -> (i32, i32) {
        one(AT.load(Relaxed))
    }
    /// Fills the whole screen, or goes back into its frame.
    pub fn fill(&mut self, on: bool) {
        if on != self.full && !self.ghost {
            self.full = on;
            self.ask(Job::Fill(on));
        }
    }
    pub fn toss(&mut self, how: Toss) {
        self.ask(Job::Toss(how));
    }
    /// Pictures per second of the screen it is on.
    pub fn hertz(&self) -> f32 {
        HERTZ.load(Relaxed) as f32
    }
    /// The mouse belongs to the view, or to the hand again.
    pub fn grab(&mut self, on: bool) {
        // a window at the bottom of the screen has no inside to keep the pointer in
        let s = self.size();
        let on = on && self.focus && s.0 >= 8 && s.1 >= 8;
        // (somebody may have come and gone again before the last wish was heard: then it holds the pointer although nobody wants that)
        if on != self.held || !on && HELD.load(Relaxed) {
            self.held = on;
            self.ask(Job::Grab(on));
        }
    }
    /// Everything that came in since the last time. False: the window was closed.
    pub fn pump(&mut self, out: &mut Vec<Ev>) -> bool {
        let n = out.len();
        out.append(&mut news());
        for m in &out[n..] {
            if let Ev::Focus(f) = m {
                self.focus = *f;
                // the window has let go of the mouse by itself already
                self.held &= *f;
            }
        }
        !self.closed()
    }
}
impl Drop for Win {
    fn drop(&mut self) {
        self.ask(Job::Bye);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        free();
    }
}
impl Own {
    fn new(full: bool, ghost: bool) -> Result<Own> {
        // a test with a real window, but only where nobody looks
        let (tame, ghost) = (ghost, ghost && (!super::stage::hidden() || super::stage::grain()));
        unsafe {
            let inst: HINSTANCE = GetModuleHandleW(None)?.into();
            let icon = |w, h| LoadImageW(Some(inst), PCWSTR(1 as _), IMAGE_ICON, GetSystemMetrics(w), GetSystemMetrics(h), LR_DEFAULTCOLOR).map_or_else(|_| LoadIconW(None, IDI_APPLICATION).unwrap_or_default(), |i| HICON(i.0));
            let c = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(proc),
                hInstance: inst,
                hIcon: icon(SM_CXICON, SM_CYICON),
                hIconSm: icon(SM_CXSMICON, SM_CYSMICON),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                lpszClassName: w!("Phosphene"),
                ..Default::default()
            };
            RegisterClassExW(&c);
            let mut wa = RECT { left: 0, top: 0, right: 1280, bottom: 720 };
            let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut wa as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
            let (sw, sh) = (wa.right - wa.left, wa.bottom - wa.top);
            let h = (sh * 3 / 4).min(sw * 27 / 64).max(400);
            let (gw, gh) = crate::args::arg("--size").and_then(|s| s.split_once(',').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((1920, 1080));
            let (w, h) = if ghost { (gw, gh) } else { (h * 16 / 9, h) };
            let mut r = RECT { left: 0, top: 0, right: w, bottom: h };
            let _ = AdjustWindowRectExForDpi(&mut r, NORMAL, false, WINDOW_EX_STYLE(0), GetDpiForSystem());
            // whoever is not shown needs no frame either
            let (w, h, look) = if ghost { (gw, gh, WS_POPUP) } else { (r.right - r.left, r.bottom - r.top, NORMAL) };
            let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("Phosphene"), w!("Phosphene"), look, wa.left + (sw - w) / 2, wa.top + (sh - h) / 2, w, h, None, None, Some(inst), None)?;
            let mut s = Own { hwnd, full: false, focus: false, held: false, old: RECT::default(), ghost, tame, raw: vec![0; 16384], last: None, hand: None };
            GHOST.set(tame);
            HIDE.set(true);
            let mut c = RECT::default();
            let _ = GetClientRect(hwnd, &mut c);
            SIZE.store(two(c.right - c.left, c.bottom - c.top), Relaxed);
            HERTZ.store(s.hertz(), Relaxed);
            if ghost {
                return Ok(s);
            }
            let d = |usage| RAWINPUTDEVICE { usUsagePage: 1, usUsage: usage, dwFlags: RAWINPUTDEVICE_FLAGS(0), hwndTarget: hwnd };
            RegisterRawInputDevices(&[d(2), d(6)], size_of::<RAWINPUTDEVICE>() as u32)?;
            SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED);
            if full {
                s.fill(true);
            }
            Ok(s)
        }
    }
    fn show(&mut self, p: Box<dyn Paint>) {
        if self.ghost {
            BY_HAND.store(false, Relaxed);
            if super::stage::grain() {
                self.grain();
            }
            return;
        }
        self.hand = Some((p, Instant::now()));
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            if !self.tame {
                let _ = SetForegroundWindow(self.hwnd);
            }
        }
    }
    /// For tests: one pixel of the real screen, in the lower left corner above the taskbar. Nobody loses the keys to it
    fn grain(&self) {
        unsafe {
            let mut r = RECT::default();
            let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT).0 as isize);
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), r.left, r.bottom - 1, 1, 1, SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED);
        }
    }
    /// One picture after the other into the middle of the window, until there are no more.
    fn paint(&mut self) {
        let Some((p, last)) = &mut self.hand else { return };
        let dt = last.elapsed().as_secs_f32();
        if dt < 0.008 {
            return;
        }
        *last = Instant::now();
        let s = one(SIZE.load(Relaxed));
        let Some((n, px)) = p.paint(dt.min(0.1), s) else {
            self.hand = None;
            BY_HAND.store(false, Relaxed);
            return;
        };
        if px.len() < (n * n) as usize {
            return;
        }
        let b = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        unsafe {
            let dc = GetDC(Some(self.hwnd));
            SetDIBitsToDevice(dc, (s.0 - n) / 2, (s.1 - n) / 2, n as u32, n as u32, 0, 0, 0, n as u32, px.as_ptr() as _, &b, DIB_RGB_COLORS);
            ReleaseDC(Some(self.hwnd), dc);
        }
    }
    fn fill(&mut self, on: bool) {
        if on == self.full || self.ghost {
            return;
        }
        self.full = on;
        unsafe {
            let shown = WINDOW_STYLE(GetWindowLongPtrW(self.hwnd, GWL_STYLE) as u32) & WS_VISIBLE;
            if on {
                let _ = GetWindowRect(self.hwnd, &mut self.old);
            }
            let r = if on { self.screen().unwrap_or(self.old) } else { self.old };
            SetWindowLongPtrW(self.hwnd, GWL_STYLE, (if on { WS_POPUP } else { NORMAL } | shown).0 as isize);
            let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOOWNERZORDER);
        }
    }
    /// For tests: what a hand does with a window. Down to the bottom of the screen, up again, or some other size.
    fn toss(&mut self, how: Toss) {
        if self.ghost {
            return;
        }
        unsafe {
            let _ = match how {
                Toss::Down => ShowWindow(self.hwnd, SW_MINIMIZE).ok(),
                Toss::Up => ShowWindow(self.hwnd, SW_RESTORE).ok(),
                Toss::Size(w, h) if !self.full => SetWindowPos(self.hwnd, None, 0, 0, w, h, SWP_NOMOVE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE),
                Toss::Size(..) => Ok(()),
            };
        }
    }
    fn screen(&self) -> Option<RECT> {
        // for tests: a screen of any shape, --window 2560,1080
        if let Some((w, h)) = crate::args::arg("--window").filter(|_| self.tame).and_then(|s| s.split_once(',').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))) {
            return Some(RECT { left: 0, top: 0, right: w, bottom: h });
        }
        unsafe {
            let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut m).as_bool().then_some(m.rcMonitor)
        }
    }
    /// Fills the screen it is on, after that has become a different one.
    fn refit(&self) {
        if !self.full || self.ghost {
            return;
        }
        unsafe {
            let mut w = RECT::default();
            let Some(r) = self.screen() else { return };
            if !IsIconic(self.hwnd).as_bool() && GetWindowRect(self.hwnd, &mut w).is_ok() && w != r {
                let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE);
            }
        }
    }
    fn hertz(&self) -> u32 {
        unsafe {
            let mut m = MONITORINFOEXW::default();
            m.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            let mut d = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            let ok = GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut m as *mut _ as _).as_bool() && EnumDisplaySettingsW(PCWSTR(m.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut d).as_bool();
            if ok && d.dmDisplayFrequency >= 24 { d.dmDisplayFrequency } else { 60 }
        }
    }
    /// The mouse belongs to the view, or to the hand again.
    fn grab(&mut self, on: bool) {
        // the pointer belongs to whoever sits in front of the computer, not to a test
        if self.tame {
            return;
        }
        let on = on && self.focus && !OVER.load(Relaxed);
        unsafe {
            if on {
                self.fence();
                HELD.store(true, Relaxed);
            } else {
                open();
            }
            if on != self.held {
                HIDE.set(on);
                if !on && self.focus {
                    // comes back in the middle of the menu; whoever went to another program finds it where it was
                    let s = one(SIZE.load(Relaxed));
                    let mut p = POINT { x: s.0 / 2, y: s.1 / 2 };
                    AT.store(two(p.x, p.y), Relaxed);
                    let _ = ClientToScreen(self.hwnd, &mut p);
                    let _ = SetCursorPos(p.x, p.y);
                }
                SetCursor(if on { None } else { LoadCursorW(None, IDC_ARROW).ok() });
            }
        }
        self.held = on;
    }
    /// Keeps the pointer inside.
    fn fence(&self) {
        unsafe {
            let mut r = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut r);
            let mut p = [POINT { x: r.left, y: r.top }, POINT { x: r.right, y: r.bottom }];
            for q in &mut p {
                let _ = ClientToScreen(self.hwnd, q);
            }
            let _ = ClipCursor(Some(&RECT { left: p[0].x, top: p[0].y, right: p[1].x, bottom: p[1].y }));
        }
    }
    /// Whether this really is the window in front, and one can see it. While the screen is locked, or somebody asks for rights,
    /// nobody is. (Nor is anybody on the desktop of a test, but there that says nothing)
    fn front(&self) -> bool {
        let (f, small) = unsafe { (GetForegroundWindow(), IsIconic(self.hwnd).as_bool()) };
        !small && (f == self.hwnd || self.tame && (f.is_invalid() || super::stage::grain()))
    }
    /// From now on the keys belong to this window, or to another one.
    fn turn(&mut self, on: bool, new: &mut Vec<Ev>) {
        // (nobody can lose what he has not had: that would be a pause before anything has begun)
        if on == self.focus {
            return;
        }
        self.focus = on;
        if !on {
            self.grab(false);
            // wherever a pen is when it comes back: that was no movement
            self.last = None;
        }
        if !self.tame {
            calm(on);
        }
        new.push(Ev::Focus(on));
    }
    /// Sleeps until something happens, tells the game about it, and does what the game wants.
    fn live(&mut self, jobs: std::sync::mpsc::Receiver<Job>) {
        let mut new: Vec<Ev> = vec![];
        let mut looked = Instant::now();
        // since when it has been otherwise than this window believes, without anybody having said so
        let mut odd: Option<Instant> = None;
        loop {
            let ms = if self.hand.is_some() { 10 } else if odd.is_some() { 20 } else if !self.focus { 100 } else if self.held { 200 } else { 1000 };
            unsafe { MsgWaitForMultipleObjectsEx(None, ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
            self.read(&mut new);
            unsafe {
                let mut m = MSG::default();
                // raw input stays where it is: it is read in one go, above
                for (a, b) in [(0, WM_INPUT - 1), (WM_INPUT + 1, u32::MAX)] {
                    while PeekMessageW(&mut m, None, a, b, PM_REMOVE).as_bool() {
                        if m.message == WM_QUIT {
                            CLOSE.store(true, Relaxed);
                        }
                        let _ = TranslateMessage(&m);
                        DispatchMessageW(&m);
                    }
                }
            }
            for m in Q.take() {
                match m {
                    // Windows calls a window active, too, that it did not let to the front. Somebody else has the keys then
                    Ev::Focus(true) if !self.front() => {}
                    Ev::Focus(f) => self.turn(f, &mut new),
                    _ => new.push(m),
                }
            }
            // ... and it does not say a word when that window gets there after all, or when somebody locks the screen
            if !self.focus || odd.is_some() || looked.elapsed().as_millis() >= 150 {
                looked = Instant::now();
                if self.front() != self.focus {
                    if odd.get_or_insert(looked).elapsed().as_millis() > 100 {
                        odd = None;
                        self.turn(!self.focus, &mut new);
                    }
                } else {
                    odd = None;
                    if self.held {
                        // now and then again: other programs open the fence without telling
                        self.fence();
                    }
                }
            }
            if MOVED.take() {
                self.refit();
                HERTZ.store(self.hertz(), Relaxed);
                new.push(Ev::Screen);
            }
            if !new.is_empty() {
                let mut q = news();
                // nobody has looked for a long time: what is that old is worth nothing
                if q.len() > 20_000 {
                    q.clear();
                }
                new.drain(..).for_each(|e| add(&mut q, e));
            }
            for j in jobs.try_iter() {
                match j {
                    Job::Show(p) => self.show(p),
                    Job::Fill(on) => self.fill(on),
                    Job::Toss(t) => self.toss(t),
                    Job::Grab(on) => self.grab(on),
                    Job::Bye => return,
                }
            }
            self.paint();
        }
    }
    fn read(&mut self, out: &mut Vec<Ev>) {
        const HEAD: u32 = size_of::<RAWINPUTHEADER>() as u32;
        if self.ghost {
            return;
        }
        loop {
            // the shortest records are shorter than the type that stands for all of them. Windows gets to know a little less
            // of the place than there is, so that even the last one can be looked at whole
            let mut size = (self.raw.len() * 8 - 64) as u32;
            let n = unsafe { GetRawInputBuffer(Some(self.raw.as_mut_ptr() as _), &mut size, HEAD) };
            if n == 0 || n == u32::MAX {
                return;
            }
            let mut at = 0usize;
            for _ in 0..n {
                // SAFETY: Windows wrote n records, each as long as it says, each starting at a multiple of eight
                let r = unsafe { &*((self.raw.as_ptr() as *const u8).add(at) as *const RAWINPUT) };
                at += (r.header.dwSize as usize).next_multiple_of(8);
                // (what is pressed before the keys belong to this window is not meant for it, and nobody would say when it is let go of)
                let kind = if self.focus { r.header.dwType } else { u32::MAX };
                if kind == RIM_TYPEMOUSE.0 {
                    self.mouse(unsafe { &r.data.mouse }, out);
                } else if kind == RIM_TYPEKEYBOARD.0 {
                    key(unsafe { &r.data.keyboard }, out);
                }
                if at + size_of::<RAWINPUTHEADER>() > self.raw.len() * 8 {
                    break;
                }
            }
        }
    }
    fn mouse(&mut self, q: &RAWMOUSE, out: &mut Vec<Ev>) {
        let (mut x, mut y) = (q.lLastX, q.lLastY);
        if q.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0 != 0 {
            // pens, remote desktops: places instead of steps
            let all = q.usFlags.0 & MOUSE_VIRTUAL_DESKTOP.0 != 0;
            let at = |v: i32, one, every| unsafe { (v as i64 * GetSystemMetrics(if all { every } else { one }) as i64 / 65535) as i32 };
            let p = (at(x, SM_CXSCREEN, SM_CXVIRTUALSCREEN), at(y, SM_CYSCREEN, SM_CYVIRTUALSCREEN));
            let o = self.last.replace(p).unwrap_or(p);
            (x, y) = (p.0 - o.0, p.1 - o.1);
        }
        if x != 0 || y != 0 {
            add(out, Ev::Turn(x, y));
        }
        let b = unsafe { q.Anonymous.Anonymous };
        let mut f = b.usButtonFlags as u32;
        // left hands may have told Windows that the right button is the first one
        if f & 15 != 0 && unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 {
            f = f & !15 | (f & 3) << 2 | (f >> 2 & 3);
        }
        for (i, k) in [LEFT, RIGHT, MIDDLE, SIDE1, SIDE2].into_iter().enumerate() {
            if f >> (i * 2) & 1 != 0 {
                out.push(Ev::Key(k, true));
            }
            if f >> (i * 2 + 1) & 1 != 0 {
                out.push(Ev::Key(k, false));
            }
        }
        if f & RI_MOUSE_WHEEL != 0 {
            let up = b.usButtonData as i16 > 0;
            out.push(Ev::Key(if up { WHEEL_UP } else { WHEEL_DOWN }, true));
            out.push(Ev::Key(if up { WHEEL_UP } else { WHEEL_DOWN }, false));
        }
    }
}
fn key(k: &RAWKEYBOARD, out: &mut Vec<Ev>) {
    let mut c = k.MakeCode;
    if k.VKey >= 0xFF || c == 0xFF {
        return;
    }
    let mut far = k.Flags as u32 & RI_KEY_E0 != 0;
    if c == 0 {
        // programs that press keys from afar only say which one it is, not where
        let s = unsafe { MapVirtualKeyW(k.VKey as u32, MAPVK_VK_TO_VSC_EX) };
        c = (s & 0xFF) as u16;
        far = s >> 8 != 0;
    }
    if c > 0 {
        out.push(Ev::Key(c & 0xFF | (far as u16) << 8, k.Flags as u32 & RI_KEY_BREAK == 0));
    }
}
impl Drop for Own {
    fn drop(&mut self) {
        self.grab(false);
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let (alt, again) = (l.0 >> 29 & 1 != 0, l.0 >> 30 & 1 != 0);
                if alt && w.0 == VK_RETURN.0 as usize {
                    if !again {
                        put(Ev::Full);
                    }
                    return LRESULT(0);
                }
                if m == WM_KEYDOWN {
                    return LRESULT(0);
                }
            }
            WM_CHAR => {
                if let Some(c) = char::from_u32(w.0 as u32) {
                    put(Ev::Char(c));
                }
                return LRESULT(0);
            }
            // Alt alone must not wake a menu that is not there
            WM_SYSCOMMAND if matches!((w.0 & 0xFFF0) as u32, SC_KEYMENU | SC_SCREENSAVE | SC_MONITORPOWER) => return LRESULT(0),
            WM_SYSCHAR => return LRESULT(0),
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                AT.store(two((l.0 & 0xFFFF) as i16 as i32, (l.0 >> 16 & 0xFFFF) as i16 as i32), Relaxed);
                if m == WM_LBUTTONDOWN || m == WM_LBUTTONUP {
                    put(Ev::Point(m == WM_LBUTTONDOWN));
                    if GHOST.get() {
                    } else if m == WM_LBUTTONDOWN {
                        SetCapture(h);
                    } else {
                        let _ = ReleaseCapture();
                    }
                }
            }
            WM_MOUSEWHEEL => put(Ev::Wheel((w.0 >> 16 & 0xFFFF) as i16 as f32 / 120.0)),
            WM_SETCURSOR if l.0 as u32 & 0xFFFF == HTCLIENT && HIDE.get() => {
                SetCursor(None);
                return LRESULT(1);
            }
            // (the upper half: it is at the bottom of the screen, as small as it gets)
            WM_ACTIVATE => put(Ev::Focus(w.0 & 0xFFFF != 0 && w.0 >> 16 & 0xFFFF == 0)),
            // (a grain that is painted as if it were the whole screen)
            WM_SIZE | WM_GETMINMAXINFO if super::stage::grain() => {}
            WM_SIZE => {
                SIZE.store(two((l.0 & 0xFFFF) as i32, (l.0 >> 16 & 0xFFFF) as i32), Relaxed);
                MOVED.set(true);
            }
            WM_MOVE | WM_DISPLAYCHANGE => MOVED.set(true),
            // another keyboard: other words on the keys
            WM_INPUTLANGCHANGE => NAMES.lock().unwrap_or_else(|e| e.into_inner()).clear(),
            WM_GETMINMAXINFO => {
                let i = &mut *(l.0 as *mut MINMAXINFO);
                i.ptMinTrackSize = POINT { x: 720, y: 460 };
                return LRESULT(0);
            }
            WM_DPICHANGED => {
                let r = &*(l.0 as *const RECT);
                if GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_POPUP.0 == 0 {
                    let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                }
                return LRESULT(0);
            }
            WM_ERASEBKGND if !BY_HAND.load(Relaxed) => return LRESULT(1),
            WM_CLOSE => {
                CLOSE.store(true, Relaxed);
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(h, m, w, l)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn none() -> Own {
        Own { hwnd: HWND::default(), full: false, focus: true, held: false, old: RECT::default(), ghost: true, tame: true, raw: vec![], last: None, hand: None }
    }
    fn mouse(x: i32, y: i32, buttons: u32, data: i16, how: MOUSE_STATE) -> RAWMOUSE {
        let mut m = RAWMOUSE { usFlags: how, lLastX: x, lLastY: y, ..Default::default() };
        m.Anonymous.Anonymous = RAWMOUSE_0_0 { usButtonFlags: buttons as u16, usButtonData: data as u16 };
        m
    }
    #[test]
    fn a_click_knows_where_the_mouse_was() {
        let (mut w, mut o) = (none(), vec![]);
        for m in [mouse(3, -1, 0, 0, MOUSE_MOVE_RELATIVE), mouse(4, 0, 0, 0, MOUSE_MOVE_RELATIVE), mouse(1, 1, RI_MOUSE_BUTTON_4_DOWN, 0, MOUSE_MOVE_RELATIVE), mouse(5, 5, 0, 0, MOUSE_MOVE_RELATIVE), mouse(0, 0, RI_MOUSE_BUTTON_4_UP, 0, MOUSE_MOVE_RELATIVE)] {
            w.mouse(&m, &mut o);
        }
        assert_eq!(o, [Ev::Turn(8, 0), Ev::Key(SIDE1, true), Ev::Turn(5, 5), Ev::Key(SIDE1, false)]);
        // both main buttons at once, whichever of them is the first one
        o.clear();
        w.mouse(&mouse(0, 0, RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN, 0, MOUSE_MOVE_RELATIVE), &mut o);
        assert!(o.contains(&Ev::Key(LEFT, true)) && o.contains(&Ev::Key(RIGHT, true)) && o.len() == 2);
    }
    #[test]
    fn wheel_and_pens() {
        let (mut w, mut o) = (none(), vec![]);
        w.mouse(&mouse(0, 0, RI_MOUSE_WHEEL, -120, MOUSE_MOVE_RELATIVE), &mut o);
        w.mouse(&mouse(0, 0, RI_MOUSE_WHEEL, 240, MOUSE_MOVE_RELATIVE), &mut o);
        assert_eq!(o, [Ev::Key(WHEEL_DOWN, true), Ev::Key(WHEEL_DOWN, false), Ev::Key(WHEEL_UP, true), Ev::Key(WHEEL_UP, false)]);
        // the first place only says where it is, the second one how far it went
        o.clear();
        w.mouse(&mouse(30000, 30000, 0, 0, MOUSE_MOVE_ABSOLUTE), &mut o);
        assert!(o.is_empty());
        w.mouse(&mouse(40000, 30000, 0, 0, MOUSE_MOVE_ABSOLUTE), &mut o);
        assert!(matches!(o[..], [Ev::Turn(x, 0)] if x > 50));
    }
    #[test]
    fn keys_are_places_on_the_keyboard() {
        let k = |make: u16, flags: u32, vk: u16| {
            let mut o = vec![];
            key(&RAWKEYBOARD { MakeCode: make, Flags: flags as u16, VKey: vk, ..Default::default() }, &mut o);
            o
        };
        assert_eq!(k(0x11, 0, 0x57), [Ev::Key(0x11, true)]);
        assert_eq!(k(0x11, RI_KEY_BREAK, 0x57), [Ev::Key(0x11, false)]);
        assert_eq!(k(0x1D, RI_KEY_E0, 0x11), [Ev::Key(0x11D, true)]);
        // what Windows makes up around the arrow keys
        assert_eq!(k(0x2A, RI_KEY_E0, 0xFF), []);
        // pressed by a program: the place is looked up
        assert_eq!(k(0, 0, 0x20), [Ev::Key(0x39, true)]);
    }
}
