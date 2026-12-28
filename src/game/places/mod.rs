//! One file for each place.
mod choir;
mod city;
mod day;
mod grey;
mod line;
mod meadow;
mod nest;
mod others;
mod reef;
mod rooms;
mod whale;

use super::*;

pub fn make(name: &str) -> Box<dyn World> {
    match name {
        "hello" => Box::new(grey::Grey::again()),
        "line" => Box::new(line::Line::new()),
        "meadow" => Box::new(meadow::Meadow::new()),
        "reef" => Box::new(reef::Reef::new()),
        "city" => Box::new(city::City::new()),
        "choir" => Box::new(choir::Choir::new()),
        "day" => Box::new(day::Day::new()),
        "nest" => Box::new(nest::Nest::new()),
        "rooms" => Box::new(rooms::Rooms::new()),
        _ => Box::new(grey::Grey::new()),
    }
}
/// In the order one gets to see them.
pub const ALL: &[&str] = &["grey", "meadow", "reef", "city", "rooms", "nest", "day", "choir", "line", "hello"];
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    /// What the wheel moves also moves by itself. But it leaves the wheel to whoever turns it, and for a while after that, too.
    #[test]
    fn nothing_stands_still_for_long() {
        let at = |touched: bool, until: i32| {
            let mut j = Journey::new("rooms");
            for i in 0..until * 60 {
                let notch = if touched && i == 300 { 1.0 } else { 0.0 };
                j.tick(1.0 / 60.0, Hands { notch, ..Hands::default() }, &[0.0; 16], 0.0);
            }
            j.axis.at
        };
        assert!(at(false, 7).abs() < 0.01 && at(false, 30) > 0.6 && at(false, 70) < -0.4);
        assert!((at(true, 28) - 0.12).abs() < 0.01 && at(true, 37) > 0.25);
    }
    /// A place comes into being within one picture, while another one is on the screen.
    #[test]
    fn none_takes_long_to_make() {
        for n in ALL {
            let mut worst = [f32::MAX; 3];
            for _ in 0..5 {
                let a = Instant::now();
                let mut j = Journey::new(n);
                let b = Instant::now();
                j.tick(1.0 / 240.0, Hands::default(), &[0.0; 16], 0.0);
                j.shot(&[0.0; 16], 0.0, |_| {});
                let c = Instant::now();
                // (what is woven on another thread has a second for it. Here five hundred pictures take less than one)
                std::thread::sleep(std::time::Duration::from_millis(40));
                let mut most = 0.0f32;
                for _ in 0..500 {
                    let t = Instant::now();
                    j.tick(1.0 / 240.0, Hands::default(), &[0.0; 16], 0.0);
                    j.shot(&[0.0; 16], 0.0, |_| {});
                    most = most.max(t.elapsed().as_secs_f32() * 1000.0);
                }
                for (w, t) in worst.iter_mut().zip([(b - a).as_secs_f32() * 1000.0, (c - b).as_secs_f32() * 1000.0, most]) {
                    *w = w.min(t);
                }
            }
            println!("{n:>8}: made in {:.3} ms, first picture {:.3} ms, longest of the next 500 {:.3} ms", worst[0], worst[1], worst[2]);
            assert!(worst.iter().all(|t| *t < 1.5), "{n} {worst:?}");
        }
    }
}
