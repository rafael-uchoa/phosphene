//! PHOSPHENE: light that is there although nothing shines. One closes one's eyes, and goes for a walk.
#![cfg_attr(not(feature = "lab"), windows_subsystem = "windows")]
// (what only the lab uses is no mistake)
#![cfg_attr(not(feature = "lab"), allow(dead_code))]

mod app;
mod args;
mod audio;
mod game;
mod gfx;
#[cfg(feature = "lab")]
mod lab;
mod sys;

/// Notebooks with two graphics chips: ask for the strong one.
#[unsafe(no_mangle)]
pub static NvOptimusEnablement: u32 = 1;
#[unsafe(no_mangle)]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;

fn main() {
    #[cfg(feature = "lab")]
    if let Some(code) = lab::run() {
        std::process::exit(code);
    }
    std::process::exit(app::run());
}
