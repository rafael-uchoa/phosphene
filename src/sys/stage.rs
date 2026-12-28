//! For tests with a real window: a desktop of its own, which is never on the screen. Whatever happens there takes nobody's
//! focus and nobody's mouse.
use std::os::windows::ffi::OsStrExt;
use windows::Win32::Foundation::*;
use windows::Win32::System::Console::*;
use windows::Win32::System::StationsAndDesktops::*;
use windows::Win32::System::Threading::*;
use windows::core::*;

const NAME: &str = "PhospheneBackstage";

/// `--grain`: on the real screen instead, but as a single pixel in a corner, and never active. Only there does one find out how evenly
/// a screen takes its pictures: nobody waits for a window that cannot be seen.
pub fn grain() -> bool {
    cfg!(feature = "lab") && crate::args::flag("--grain")
}
/// Does this program run where nobody sees it? (It is asked for every picture, and stays where it is.)
pub fn hidden() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| {
        if grain() {
            return true;
        }
        let mut b = [0u16; 64];
        unsafe {
            let Ok(d) = GetThreadDesktop(GetCurrentThreadId()) else { return false };
            let ok = GetUserObjectInformationW(HANDLE(d.0), UOI_NAME, Some(b.as_mut_ptr() as _), size_of_val(&b) as u32, None).is_ok();
            let n = b.iter().position(|c| *c == 0).unwrap_or(0);
            ok && String::from_utf16_lossy(&b[..n]) == NAME
        }
    })
}
/// `--backstage …`: starts itself again over there with the same arguments, and waits.
pub fn play() -> i32 {
    let go = || -> Result<i32> {
        let mut name: Vec<u16> = NAME.encode_utf16().chain([0]).collect();
        let exe: Vec<u16> = std::env::current_exe().unwrap_or_default().as_os_str().encode_wide().chain([0]).collect();
        let mut line = String::from("phosphene");
        for a in std::env::args().skip(1).filter(|a| a != "--backstage") {
            line += &format!(" \"{a}\"");
        }
        let mut line: Vec<u16> = line.encode_utf16().chain([0]).collect();
        unsafe {
            let d = CreateDesktopW(PCWSTR(name.as_ptr()), None, None, DESKTOP_CONTROL_FLAGS(0), GENERIC_ALL.0, None)?;
            let s = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, lpDesktop: PWSTR(name.as_mut_ptr()), dwFlags: STARTF_USESTDHANDLES, hStdOutput: GetStdHandle(STD_OUTPUT_HANDLE).unwrap_or_default(), hStdError: GetStdHandle(STD_ERROR_HANDLE).unwrap_or_default(), ..Default::default() };
            let mut p = PROCESS_INFORMATION::default();
            CreateProcessW(PCWSTR(exe.as_ptr()), Some(PWSTR(line.as_mut_ptr())), None, None, true, PROCESS_CREATION_FLAGS(0), None, None, &s, &mut p)?;
            // nobody can see what it is waiting for, so nobody would ever end it
            let long = crate::args::arg("--sec").and_then(|s| s.parse::<f32>().ok()).unwrap_or(30.0) + 45.0;
            if WaitForSingleObject(p.hProcess, (long * 1000.0) as u32) != WAIT_OBJECT_0 {
                let _ = TerminateProcess(p.hProcess, 99);
                WaitForSingleObject(p.hProcess, 5000);
            }
            let mut c = 0;
            GetExitCodeProcess(p.hProcess, &mut c)?;
            let _ = (CloseHandle(p.hProcess), CloseHandle(p.hThread), CloseDesktop(d));
            Ok(c as i32)
        }
    };
    go().unwrap_or_else(|e| {
        eprintln!("no backstage: {e}");
        1
    })
}
