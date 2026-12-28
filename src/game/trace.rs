//! The way somebody has come: through all places, as one long line. Every gate turns the world, and the line does not notice.
use super::*;

/// How one was there: every fifth of a second, in steps of a second's walk.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    pub me: Vec3,
    pub guide: Vec3,
    pub place: u8,
    /// a step of the scale that was sung here, or -99
    pub sung: i32,
}
/// How the first minutes really were: for whoever comes after.
#[derive(Clone, Copy, Debug)]
pub struct First {
    pub t: f32,
    pub at: Vec3,
    pub turn: Quat,
    pub sung: Option<i32>,
}
#[derive(Default)]
pub struct Trace {
    pub way: Vec<Spot>,
    /// photographs: at which spot, which page of the album
    pub photos: Vec<(usize, u32)>,
    pub first: Vec<First>,
    /// how one went ahead of somebody in the end: the last time, and this time
    pub led: Vec<First>,
    pub leads: Vec<First>,
    at: Vec3,
    turn: Quat,
    last: Vec3,
    wait: f32,
    sung: Option<i32>,
    first_t: f32,
}
impl Trace {
    /// A new beginning, for whoever follows the one who went ahead the last time.
    pub fn after(led: Vec<First>) -> Trace {
        Trace { led, ..Default::default() }
    }
    pub fn again(way: Vec<Spot>, photos: Vec<(usize, u32)>, first: Vec<First>, led: Vec<First>) -> Trace {
        Trace { way, photos, first, led, ..Default::default() }
    }
    /// `unit`: how far one gets here in a second.
    pub fn follow(&mut self, dt: f32, me: &Me, guide: Vec3, unit: f32, place: u8, sung: Option<i32>) {
        let p = me.at();
        let d = (p - self.last) / unit.max(1e-3);
        self.last = p;
        if d.length_squared() < 0.25 && d.is_finite() {
            self.at += self.turn * d;
        }
        self.sung = sung.or(self.sung);
        self.wait += dt;
        if self.wait < 0.2 {
            return;
        }
        self.wait = 0.0;
        if place == 9 && self.leads.len() < 3000 {
            self.leads.push(First { t: self.leads.len() as f32 * 0.2, at: p, turn: me.rot, sung: self.sung.take() });
        }
        if place > 7 {
            return;
        }
        if place == 0 && self.first_t < 240.0 && (self.way.is_empty() || self.way[0].place == 0) {
            self.first.push(First { t: self.first_t, at: p, turn: me.rot, sung: self.sung });
            self.first_t += 0.2;
        }
        let moved = self.way.last().is_none_or(|w| w.me.distance_squared(self.at) > 0.002 || w.place != place);
        if (moved || self.sung.is_some()) && self.way.len() < 20_000 {
            let g = self.at + self.turn * ((guide - p) / unit.max(1e-3)).clamp_length_max(2.5);
            self.way.push(Spot { me: self.at, guide: g, place, sung: self.sung.unwrap_or(-99) });
            self.sung = None;
        }
    }
    /// Everything around one has been turned, moved, or made larger: one is at `p` now, and what was `q` is `r * q`.
    pub fn moved(&mut self, p: Vec3, r: Quat) {
        self.last = p;
        self.turn = (self.turn * r.inverse()).normalize();
    }
    pub fn keep(&mut self, page: u32) {
        let at = self.way.len().saturating_sub(1);
        self.photos.retain(|p| p.1 != page);
        self.photos.push((at, page));
    }
}
