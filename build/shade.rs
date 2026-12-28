//! From HLSL to bytecode. Used twice: by `build.rs`, so that a player's machine never compiles anything, and by the lab,
//! so that a changed shader can be looked at without building the game again.
//!
//! A shader file says itself what is in it: `//! entry target` lines at its top, one for each program.
use std::collections::BTreeMap;
use std::ffi::CString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::{env, fs};
use windows::Win32::Graphics::Direct3D::{Fxc::*, ID3DBlob, ID3DInclude};
use windows::core::PCSTR;

#[derive(Clone, Debug)]
pub struct Job {
    /// `file.entry`, how the game asks for it
    pub name: String,
    pub file: PathBuf,
    pub entry: String,
    pub target: String,
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(list) = fs::read_dir(dir) else { return };
    let mut list: Vec<PathBuf> = list.flatten().map(|e| e.path()).collect();
    list.sort();
    for p in list {
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|e| e == "hlsl" || e == "hlsli") {
            out.push(p);
        }
    }
}
pub fn files(root: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    walk(root, &mut v);
    v
}
/// Every program in every shader file.
pub fn jobs(root: &Path) -> Vec<Job> {
    let mut v = vec![];
    for file in files(root).into_iter().filter(|p| p.extension().is_some_and(|e| e == "hlsl")) {
        let text = fs::read_to_string(&file).unwrap_or_default();
        let stem = file.file_stem().unwrap().to_string_lossy().to_string();
        for l in text.lines().map_while(|l| l.strip_prefix("//!")) {
            let w: Vec<&str> = l.split_whitespace().collect();
            if let [entry, target] = w[..]
                && target.contains("_5_0")
            {
                v.push(Job { name: format!("{stem}.{entry}"), file: file.clone(), entry: entry.into(), target: target.into() });
            }
        }
    }
    v
}
/// The text of a file with everything it includes, each file once.
fn expand(root: &Path, file: &Path, seen: &mut Vec<PathBuf>, out: &mut String) -> Result<(), String> {
    if seen.iter().any(|p| p == file) {
        return Ok(());
    }
    seen.push(file.to_path_buf());
    let text = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let name = file.strip_prefix(root).unwrap_or(file).to_string_lossy().replace('\\', "/");
    *out += &format!("#line 1 \"{name}\"\n");
    for (i, l) in text.lines().enumerate() {
        if let Some(inc) = l.trim_start().strip_prefix("#include") {
            let inc = inc.trim().trim_matches('"');
            expand(root, &root.join(inc), seen, out)?;
            *out += &format!("#line {} \"{name}\"\n", i + 2);
        } else {
            *out += l;
            out.push('\n');
        }
    }
    Ok(())
}
fn bytes(b: &ID3DBlob) -> &[u8] {
    unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()) }
}
fn hash(parts: &[&str]) -> u64 {
    parts.iter().flat_map(|p| p.bytes().chain([0])).fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}
/// What came out, and what the compiler had to say about it.
pub fn compile(root: &Path, cache: &Path, j: &Job, best: bool) -> Result<(Vec<u8>, String), String> {
    let mut src = String::new();
    expand(root, &j.file, &mut vec![], &mut src)?;
    let level = if best { D3DCOMPILE_OPTIMIZATION_LEVEL3 } else { D3DCOMPILE_OPTIMIZATION_LEVEL1 };
    let key = cache.join(format!("{:016x}.dxbc", hash(&[&src, &j.entry, &j.target, &level.to_string()])));
    if let Ok(b) = fs::read(&key)
        && !b.is_empty()
    {
        return Ok((b, String::new()));
    }
    let c = |s: &str| CString::new(s).unwrap();
    let (e, t, f) = (c(&j.entry), c(&j.target), c(&j.name));
    let (mut code, mut err) = (None, None);
    let r = unsafe { D3DCompile(src.as_ptr() as _, src.len(), PCSTR(f.as_ptr() as _), None, None::<&ID3DInclude>, PCSTR(e.as_ptr() as _), PCSTR(t.as_ptr() as _), level, 0, &mut code, Some(&mut err)) };
    let say: String = err.iter().map(|e| String::from_utf8_lossy(bytes(e)).trim_end_matches('\0').to_string()).collect();
    match (r, code) {
        (Ok(()), Some(b)) => {
            let b = bytes(&b).to_vec();
            let _ = fs::create_dir_all(cache);
            // (written under another name first: two builds at once must not read half a file)
            let tmp = key.with_extension(format!("{}", std::process::id()));
            if fs::write(&tmp, &b).is_ok() {
                let _ = fs::rename(&tmp, &key);
            }
            Ok((b, say))
        }
        _ => Err(format!("{}:\n{say}", j.name)),
    }
}
/// All of them at once, on as many threads as there are.
pub fn all(root: &Path, cache: &Path, jobs: &[Job], best: bool, mut done: impl FnMut(&Job, f32, &str)) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, f32, Result<(Vec<u8>, String), String>)>> = Mutex::new(vec![]);
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(4).clamp(2, 16).min(jobs.len().max(1));
    std::thread::scope(|s| {
        for _ in 0..n {
            // (the compiler goes deep into large shaders)
            let _ = std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || {
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    let Some(j) = jobs.get(i) else { return };
                    let t = std::time::Instant::now();
                    let r = compile(root, cache, j, best);
                    out.lock().unwrap().push((i, t.elapsed().as_secs_f32(), r));
                }
            });
        }
    });
    let (mut map, mut bad) = (BTreeMap::new(), String::new());
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|o| o.0);
    for (i, s, r) in out {
        match r {
            Ok((b, say)) => {
                done(&jobs[i], s, &say);
                map.insert(jobs[i].name.clone(), b);
            }
            Err(e) => bad += &format!("{e}\n"),
        }
    }
    if bad.is_empty() { Ok(map) } else { Err(bad) }
}
/// Where finished shaders are kept between builds.
pub fn cache(manifest: &Path) -> PathBuf {
    static C: OnceLock<PathBuf> = OnceLock::new();
    C.get_or_init(|| env::var_os("CARGO_TARGET_DIR").map_or_else(|| manifest.join("target"), PathBuf::from).join("shader-cache")).clone()
}
