//! Somebody wants to go on and does not get anywhere: there is something in the way that the other light knows nothing of. But the way
//! one has come is certainly free. So it leads back along it for a bit, and if that was not enough, farther the next time.
use glam::Vec3;

#[derive(Default)]
pub struct Lost {
    /// the way one has come, a spot every two metres
    way: Vec<Vec3>,
    /// one has been around here for so long, and wanted to get away
    mark: Vec3,
    stuck: f32,
    /// to which of the spots it leads back
    back: Option<usize>,
    /// how many of them it was the last time, and how long ago that is
    far: usize,
    ago: f32,
}
impl Lost {
    /// Where the other light has to go now, if one does not get on. `tries`: one wants to get somewhere. `known`: from there it knows the way.
    pub fn tick(&mut self, dt: f32, me: Vec3, tries: bool, known: impl Fn(Vec3) -> bool) -> Option<Vec3> {
        if me.distance(self.mark) > 4.0 {
            (self.mark, self.stuck) = (me, 0.0);
        }
        self.stuck += if tries { dt } else { 0.0 };
        self.ago += dt;
        let Some(to) = self.back else {
            if self.way.last().is_none_or(|p| p.distance(me) > 2.0) && self.way.len() < 50_000 {
                self.way.push(me);
            }
            if self.stuck > 4.0 {
                self.far = if self.ago < 30.0 { (self.far * 2).clamp(6, self.way.len().max(6)) } else { 6 };
                self.back = Some((0..self.way.len().saturating_sub(self.far)).rev().find(|i| known(self.way[*i])).unwrap_or(0));
                self.stuck = 0.0;
            }
            return None;
        };
        // one is this far already. (Where the way has crossed itself, it takes the short one)
        if let Some(i) = self.way.iter().position(|p| p.distance(me) < 2.5) {
            self.way.truncate(i + 1);
        }
        let last = self.way.len() - 1;
        if last <= to || self.way[last].distance(me) > 12.0 {
            // there, or somewhere else, because one wanted to
            (self.back, self.stuck, self.ago) = (None, 0.0, 0.0);
            return None;
        }
        // always a few metres ahead, and closer if there is a corner in between
        let ahead = if self.stuck > 1.5 { 3.0 } else { 7.0 };
        let mut i = last;
        while i > to && self.way[i].distance(me) < ahead {
            i -= 1;
        }
        Some(self.way[i])
    }
}
/// Into a dead end and against its wall: back out of it, and as soon as one goes on by oneself it is over.
#[test]
fn back_out_of_a_dead_end() {
    let (mut l, dt) = (Lost::default(), 1.0 / 60.0);
    let mut me = Vec3::ZERO;
    for _ in 0..600 {
        me.x = (me.x + 7.0 * dt).min(40.0);
        me.z = 3.0 * (me.x * 0.2).sin();
        assert!(l.tick(dt, me, true, |_| true).is_none() || me.x >= 40.0);
    }
    // (now it leads: whoever follows gets out)
    let from = me;
    let mut t = 0.0;
    loop {
        let Some(to) = l.tick(dt, me, true, |_| true) else {
            if me.distance(from) > 4.0 { break }
            t += dt;
            assert!(t < 10.0);
            continue;
        };
        me += (to - me).clamp_length_max(7.0 * dt);
        t += dt;
        assert!(t < 10.0);
    }
    assert!(from.distance(me) > 8.0);
    // and nobody is led who only looks around
    assert!((0..6000).all(|_| l.tick(dt, me, false, |_| true).is_none()));
    // (whoever runs into the same wall for an hour is led farther and farther back, but never farther than they have come)
    (l, me) = (Lost::default(), Vec3::ZERO);
    for _ in 0..216_000 {
        match l.tick(dt, me, true, |_| true) {
            Some(to) => me += (to - me).clamp_length_max(7.0 * dt),
            None => me = Vec3::new((me.x + 7.0 * dt).min(40.0), 0.0, 3.0 * (me.x * 0.2).sin()),
        }
        assert!(l.far < 64);
    }
}
