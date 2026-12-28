//! Compiles the shaders and tells Windows who the program is: its icon, its version, what it asks for.
use std::path::Path;
use std::{env, fs};

#[path = "build/icon.rs"]
mod icon;
#[path = "build/res.rs"]
mod res;
#[path = "build/shade.rs"]
mod shade;

fn main() {
    let home = env::var("CARGO_MANIFEST_DIR").unwrap();
    let (home, out) = (Path::new(&home), env::var("OUT_DIR").unwrap());
    let root = home.join("shaders");
    for f in ["build", "build.rs", "shaders"] {
        println!("cargo:rerun-if-changed={f}");
    }
    let jobs = shade::jobs(&root);
    let made = shade::all(&root, &shade::cache(home), &jobs, true, |j, s, say| {
        if s > 60.0 {
            println!("cargo:warning={} took {s:.0} s to compile", j.name);
        }
        // (X3571: pow of something the compiler cannot prove to be positive. X4000: the same about variables. X3557: where a place has nothing
        // solid in it, a ray is done after one step)
        for l in say.lines().filter(|l| l.contains("warning") && !["X3571", "X4000", "X3557"].iter().any(|x| l.contains(x))) {
            println!("cargo:warning={}: {l}", j.name);
        }
    });
    let made = match made {
        Ok(m) => m,
        Err(e) => {
            for l in e.lines() {
                println!("cargo:warning={l}");
            }
            panic!("shaders do not compile");
        }
    };
    let mut table = String::from("pub static SHADERS: &[(&str, &[u8])] = &[\n");
    for (name, b) in &made {
        let p = Path::new(&out).join(format!("{name}.dxbc"));
        fs::write(&p, b).unwrap();
        table += &format!("    ({name:?}, include_bytes!({:?})),\n", p.to_string_lossy());
    }
    table += "];\n";
    fs::write(Path::new(&out).join("shaders.rs"), table).unwrap();
    res::link(&out);
}
