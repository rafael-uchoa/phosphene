//! The part of an exe that Windows reads: icon, version, manifest. Written by hand, so that no resource compiler is needed.
use std::path::Path;
use std::{env, fs};

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="Phosphene" version="1.0.0.0"/>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
  </application></compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
  </windowsSettings></application>
</assembly>
"#;

/// One entry of a compiled resource file.
fn entry(o: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    o.extend((data.len() as u32).to_le_bytes());
    o.extend(32u32.to_le_bytes());
    for v in [0xFFFF, kind, 0xFFFF, id, 0, 0, 0x1010, 0x409, 0, 0, 0, 0] {
        o.extend(u16::to_le_bytes(v));
    }
    o.extend(data);
    o.resize(o.len().next_multiple_of(4), 0);
}
/// One node of the version tree: its size, the size of its value, text or not, its name, the value, what hangs below.
fn node(key: &str, text: bool, val: &[u8], kids: &[Vec<u8>]) -> Vec<u8> {
    let mut o = vec![0u8; 6];
    for c in key.encode_utf16().chain([0]) {
        o.extend(c.to_le_bytes());
    }
    o.resize(o.len().next_multiple_of(4), 0);
    o.extend(val);
    for k in kids {
        o.resize(o.len().next_multiple_of(4), 0);
        o.extend(k);
    }
    let n = o.len() as u16;
    o[0..2].copy_from_slice(&n.to_le_bytes());
    // text is counted in letters, everything else in bytes
    let v = if text { val.len() / 2 } else { val.len() } as u16;
    o[2..4].copy_from_slice(&v.to_le_bytes());
    o[4..6].copy_from_slice(&(text as u16).to_le_bytes());
    o
}
fn version() -> Vec<u8> {
    let num = |k: &str| env::var(k).unwrap().parse::<u32>().unwrap();
    let (hi, lo) = (num("CARGO_PKG_VERSION_MAJOR") << 16 | num("CARGO_PKG_VERSION_MINOR"), num("CARGO_PKG_VERSION_PATCH") << 16);
    let fixed: Vec<u8> = [0xFEEF04BDu32, 0x10000, hi, lo, hi, lo, 0x3F, 0, 0x40004, 1, 0, 0, 0].iter().flat_map(|v| v.to_le_bytes()).collect();
    let v = env::var("CARGO_PKG_VERSION").unwrap();
    let say = |k: &str, s: &str| node(k, true, &s.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()).collect::<Vec<u8>>(), &[]);
    let words = [say("FileDescription", "Phosphene"), say("FileVersion", &v), say("InternalName", "phosphene"), say("OriginalFilename", "phosphene.exe"), say("ProductName", "Phosphene"), say("ProductVersion", &v)];
    let table = node("StringFileInfo", true, &[], &[node("040904B0", true, &[], &words)]);
    let langs = node("VarFileInfo", true, &[], &[node("Translation", false, &[0x09, 0x04, 0xB0, 0x04], &[])]);
    node("VS_VERSION_INFO", false, &fixed, &[table, langs])
}
pub fn link(out: &str) {
    let mut o = vec![];
    // every such file starts with an empty entry
    o.extend(0u32.to_le_bytes());
    o.extend(32u32.to_le_bytes());
    for v in [0xFFFFu16, 0, 0xFFFF, 0, 0, 0, 0, 0, 0, 0, 0, 0] {
        o.extend(v.to_le_bytes());
    }
    // the icon: its pictures one by one, and a list that ties them together
    let all = super::icon::all();
    let mut list: Vec<u8> = [0u16, 1, all.len() as u16].iter().flat_map(|v| v.to_le_bytes()).collect();
    for (i, (n, p)) in all.iter().enumerate() {
        entry(&mut o, 3, i as u16 + 1, p);
        // (256 is written as 0)
        list.extend([*n as u8, *n as u8, 0, 0, 1, 0, 32, 0]);
        list.extend((p.len() as u32).to_le_bytes());
        list.extend((i as u16 + 1).to_le_bytes());
    }
    entry(&mut o, 14, 1, &list);
    entry(&mut o, 16, 1, &version());
    entry(&mut o, 24, 1, MANIFEST.as_bytes());
    let p = Path::new(out).join("phosphene.res");
    fs::write(&p, o).unwrap();
    if env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc") {
        println!("cargo:rustc-link-arg-bins={}", p.display());
        println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
    }
}
