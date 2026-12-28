//! From place to place. Holds the one that is here and the one behind the next opening, and changes over so that nobody notices.
use super::*;
use crate::audio::{Heard, Scene};
use crate::gfx::{Band, Mark, Place, Shot};
use glam::Vec4;

struct Beyond {
    world: Box<dyn World>,
    /// its number, for the ears
    id: u32,
    door: Door,
    gate: Gate,
    /// it is the place one comes from
    behind: bool,
    /// how wide the opening was when one went through
    wide: f32,
    /// the way and the opening as they were in the last picture: some openings grow, and some come rolling along
    was: (Gate, Door),
}
pub struct Journey {
    here: Box<dyn World>,
    beyond: Option<Beyond>,
    pub me: Me,
    /// counts places: records from before the last change speak of another one
    era: f32,
    order: f32,
    stand: (Vec3, Quat),
    pub now: f32,
    clock: f64,
    pub guide: Guide,
    pub song: Song,
    pub pulses: Vec<Pulse>,
    pub axis: Axis,
    pub still: f32,
    pub cues: Vec<Cue>,
    pub trip: f32,
    /// how far one may look around: tangent of half the vertical angle, and how much the lens bends
    pub lens: (f32, f32),
    was_lens: (f32, f32),
    /// how much light spills over in the eye: every place wants another amount, and the eye gets used to it
    shine: f32,
    dt: f32,
    hands: Hands,
    motes: Vec<Mote>,
    pub marks: Vec<Mark>,
    line: Vec<Vec4>,
    bands: Vec<Band>,
    /// the place has changed since somebody last asked
    pub changed: bool,
    passed: f32,
    pub trace: Trace,
    /// which page of the album the picture on the screen should be kept on
    pub snap: Option<u32>,
    snapped: [bool; 2],
    /// the number of the place one is in: every one that is made gets its own
    id: u32,
    /// so many times round
    pub round: u32,
    /// what whoever holds the game wants the eyes to do: shut (1), looking at something in front of them
    pub lids: f32,
    pub dim: f32,
}
fn number() -> u32 {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
impl Journey {
    pub fn new(place: &str) -> Journey {
        let here = places::make(place);
        let stand = here.start();
        let mut guide = Guide::new();
        guide.put(stand.0 + stand.1 * Vec3::new(1.0, 0.5, 8.0));
        Journey {
            here,
            beyond: None,
            me: Me { pos: stand.0.extend(0.0), rot: stand.1, ..Default::default() },
            era: 1.0,
            order: 1.0,
            stand,
            now: 0.0,
            clock: 0.0,
            guide,
            song: Song::default(),
            pulses: vec![],
            axis: Axis::default(),
            still: 0.0,
            cues: vec![],
            trip: 0.6,
            lens: (0.72, 0.35),
            was_lens: (0.72, 0.35),
            shine: Eye::default().shine,
            dt: 1.0 / 240.0,
            hands: Hands::default(),
            motes: vec![],
            marks: vec![],
            line: vec![],
            bands: vec![],
            changed: true,
            passed: 0.0,
            trace: Trace::default(),
            snap: None,
            snapped: [false; 2],
            id: number(),
            round: 0,
            lids: 0.0,
            dim: 0.0,
        }
    }
    /// Goes on in some place, with everything one has behind one.
    pub fn from(place: &str, trace: Trace, round: u32) -> Journey {
        let mut j = Journey::new(place);
        (j.trace, j.round) = (trace, round);
        // (what one has seen here already is in the album)
        let p = j.place() as u32;
        j.snapped = [0, 1].map(|k| j.trace.photos.iter().any(|q| q.1 == p * 2 + k));
        let me = j.me.at();
        j.trace.moved(me, Quat::IDENTITY);
        j
    }
    /// Which place it is, counted in the order one gets to see them.
    pub fn place(&self) -> u8 {
        places::ALL.iter().position(|n| *n == self.here.id()).unwrap_or(0) as u8
    }
    pub fn here(&self) -> &dyn World {
        &*self.here
    }
    /// For whoever looks for a mistake: where everybody is.
    #[cfg(feature = "lab")]
    pub fn whereabouts(&self) -> String {
        let (me, a) = (self.me.at(), self.me.ahead());
        let door = self.here.door().map_or("none".into(), |d| format!("{} at {:.1} wide {:.2} open {:.2}, {:.1} to go", d.kind, d.at, d.wide, d.open, -d.beyond(me)));
        let seen = (0..4).map(|i| format!("{:.1}", self.me.ext[i])).collect::<Vec<_>>().join(" ");
        format!("{} at {me:.1} looking {a:.2} speed {:.1}  guide {:.1} ({:.1} away) wants {:.1}  door {door}  told {:.2?}  ext {seen}", self.here.id(), self.me.speed(), self.guide.at, (self.guide.at - me).length(), self.guide.goal, &self.here.told()[..4])
    }
    /// Stand there from the next picture on.
    pub fn stand(&mut self, at: Vec3, turn: Quat) {
        self.stand = (at, turn);
        self.order = 1.0;
        self.me.pos = at.extend(0.0);
        self.me.rot = turn;
    }
    /// The newest that is known about whoever looks.
    pub fn hear(&mut self, me: Option<Me>) {
        if let Some(m) = me
            && m.ext[3].w == self.era
        {
            self.me = m;
        }
    }
    pub fn tick(&mut self, dt: f32, hands: Hands, env: &[f32; 16], beat: f32) {
        self.dt = dt;
        self.hands = hands;
        // (after a few hours a single one would be too coarse for such small steps)
        self.clock += dt as f64;
        self.now = self.clock as f32;
        self.passed += dt;
        // ---- stillness comes slowly and goes at once
        self.still = if hands.idle() { (self.still + dt / 7.0).min(1.0) } else { near(self.still, 0.0, 5.0, dt) };
        // ---- the hidden direction
        let a = &mut self.axis;
        a.want += hands.notch * 0.12 + hands.push * 0.55 * dt;
        let k = 9.0;
        a.speed += ((a.want - a.at) * k * k - a.speed * 2.0 * k) * dt;
        a.at += a.speed * dt;
        // ---- voices
        for p in &mut self.pulses {
            p.age += dt;
        }
        self.pulses.retain(|p| p.age < 6.0);
        // (no more than eight are drawn. When there are many the oldest die away sooner, instead of being gone all at once)
        let many = self.pulses.len().saturating_sub(6);
        self.pulses[..many].iter_mut().for_each(|p| p.strong *= (-14.0 * dt).exp());
        let up = self.me.ahead().dot(self.me.up.truncate().normalize_or(Vec3::Y));
        let at = self.me.at() + self.me.ahead() * 0.4 - self.me.up.truncate() * 0.3;
        let sung = self.song.tick(dt, self.now, hands.sing, up, at, &mut self.pulses, &mut self.cues);
        let first = places::ALL.iter().position(|n| *n == self.here.id()).unwrap_or(0);
        if self.guide.glow > 0.6 && first < 8 {
            self.song.call(dt, self.now, 2 + first / 2);
        }
        if self.guide.glow > 0.3
            && let Some(s) = self.song.due(self.now)
        {
            self.guide.sing(s, &mut self.pulses, &mut self.cues);
        }
        // ---- the places
        self.guide.size = near(self.guide.size, self.guide.wide, 1.5, dt);
        self.guide.wide = 0.75;
        let (mut twist, mut zoom) = (None, None);
        let mut c = Ctx { dt, now: self.now, me: self.me, hands, outside: false, guide: &mut self.guide, pulses: &mut self.pulses, axis: &mut self.axis, cues: &mut self.cues, env, beat, still: self.still, sung, twist: &mut twist, zoom: &mut zoom, trace: &self.trace };
        self.here.tick(&mut c);
        let place = places::ALL.iter().position(|n| *n == self.here.id()).unwrap_or(0) as u8;
        self.trace.follow(dt, &self.me, self.guide.at, self.here.unit(), place, sung);
        self.photographs(place);
        if let Some(q) = twist
            && self.order == 0.0
        {
            self.stand.1 = q;
            self.order = 3.0;
            self.era += 1.0;
            self.me.rot = q * self.me.rot;
            self.me.pos = (q * self.me.at()).extend(self.me.pos.w);
            self.trace.moved(self.me.at(), q);
        }
        if let Some(f) = zoom
            && self.order == 0.0
        {
            self.stand.0 = Vec3::splat(f);
            self.order = 4.0;
            self.era += 1.0;
            self.me.pos = (self.me.at() * f).extend(self.me.pos.w);
            self.me.vel *= f;
            self.trace.moved(self.me.at(), Quat::IDENTITY);
            self.guide.grow(f);
            for p in &mut self.pulses {
                (p.at, p.speed, p.wide) = (p.at * f, p.speed * f, p.wide * f);
            }
            if let Some(b) = &mut self.beyond {
                b.wide *= f;
                b.gate = b.gate.grown(f);
                b.was.0 = b.was.0.grown(f);
                for d in [&mut b.door, &mut b.was.1] {
                    (d.at, d.wide) = (d.at * f, d.wide * f);
                }
            }
        }
        if let Some(b) = &mut self.beyond {
            // (it lives, but nothing in it knows of us yet)
            let g = b.gate;
            let mut me = self.me;
            me.pos = g.point(self.me.at()).extend(0.0);
            me.rot = g.turn(self.me.rot);
            let (mut nobody, mut none, mut still, mut twist, mut zoom) = (Guide::new(), vec![], Axis::default(), None, None);
            let mut c = Ctx { dt, now: self.now, me, hands: Hands::default(), outside: true, guide: &mut nobody, pulses: &mut none, axis: &mut still, cues: &mut self.cues, env, beat, still: 0.0, sung: None, twist: &mut twist, zoom: &mut zoom, trace: &self.trace };
            b.world.tick(&mut c);
        }
        self.guide.tick(dt);
        self.openings();
    }
    /// Two from every place: one of how it was, one of when something happened.
    fn photographs(&mut self, place: u8) {
        self.snap = None;
        if place > 7 || self.here.id() == "hello" {
            return;
        }
        let which = if self.passed > 9.0 && !self.snapped[0] && self.guide.glow < 2.0 { 0 } else if self.here.moment() && !self.snapped[1] { 1 } else { return };
        self.snapped[which] = true;
        let page = place as u32 * 2 + which as u32;
        self.trace.keep(page);
        self.snap = Some(page);
    }
    fn openings(&mut self) {
        let door = self.here.door();
        // the way back closes behind one, and only then the way ahead can open
        if let Some(b) = &mut self.beyond
            && b.behind
        {
            let far = -b.door.beyond(self.me.at());
            let shut = if far > 2.0 || self.passed > 4.0 { 1.0 } else { 0.0 };
            if b.door.kind > 4.5 {
                // a mouth dwindles, and what is in it with it
                b.door.open = (b.door.open - self.dt / 3.0 * shut).max(0.0);
                let (there, was) = (b.gate.point(b.door.at), b.door.wide);
                b.door.wide = b.wide * ease(b.door.open).max(1e-3);
                b.gate.scale *= was / b.door.wide;
                b.gate.shift = Vec3::ZERO;
                b.gate.shift = there - b.gate.point(b.door.at);
            } else if b.door.kind > 3.5 {
                // one was in a ball: it grows until its rim is far away. (And it always grows faster than one flies: whoever is pushed
                // back out by something, or turns round at once, would be outside of it, and there is nothing there)
                b.door.open = (b.door.open - self.dt / 5.0).max(0.0);
                let me = (self.me.at() - b.door.at).length() + self.me.speed() * 0.08;
                b.door.wide = (b.wide * (5.6 * ease(1.0 - b.door.open)).exp()).max(me * 1.04);
            } else {
                b.door.open = (b.door.open - shut * self.dt / 1.4).max(0.0);
            }
            if b.door.open <= 0.0 || door.is_some() {
                self.beyond = None;
            }
        }
        let Some(d) = door else {
            if self.beyond.as_ref().is_some_and(|b| !b.behind) {
                self.beyond = None;
            }
            return;
        };
        if d.kind > 5.5 {
            // nothing is left here: the next place begins with the same picture
            if self.order == 0.0
                && let Some(n) = self.here.next()
            {
                let world = places::make(n);
                let (at, turn) = world.arrival();
                let door = Door { kind: 0.0, open: 0.0, ..d };
                let gate = Gate::between(d.at, d.turn, at, turn, d.scale);
                self.beyond = Some(Beyond { gate, world, id: number(), door, behind: false, wide: 0.0, was: (gate, door) });
                self.change();
            }
            return;
        }
        if self.beyond.is_none()
            && let Some(n) = self.here.next()
        {
            let world = places::make(n);
            let (at, turn) = world.arrival();
            let gate = Gate::through(&d, at, turn);
            self.beyond = Some(Beyond { gate, world, id: number(), door: d, behind: false, wide: d.wide, was: (gate, d) });
        }
        if let Some(b) = &mut self.beyond
            && !b.behind
        {
            let (at, turn) = b.world.arrival();
            b.gate = Gate::through(&d, at, turn);
            b.door = d;
            // ---- through
            let far = d.beyond(self.me.at());
            // (a ball does not open, it fades in: before it is all there, going in would show)
            let enough = if d.kind > 2.5 && d.kind < 3.5 { 0.999 } else { 0.05 };
            if d.open > enough && far > 0.0 && (far < 6.0 || d.kind > 2.5) && self.order == 0.0 {
                self.change();
            }
        }
    }
    fn change(&mut self) {
        let Some(b) = self.beyond.take() else { return };
        let g = b.gate;
        let old = std::mem::replace(&mut self.here, b.world);
        let was = std::mem::replace(&mut self.id, b.id);
        for p in &mut self.pulses {
            p.at = g.carry(&b.door, p.at).0;
            p.speed *= g.scale;
        }
        let (at, turn) = g.carry(&b.door, self.me.at());
        self.guide.through(&g, &b.door, self.me.at());
        self.me.pos = at.extend(0.0);
        self.me.rot = (turn * self.me.rot).normalize();
        self.me.vel = (turn * self.me.vel.truncate() * g.scale).extend(0.0);
        self.me.up = (turn * self.me.up.truncate()).extend(self.me.up.w);
        // (what the old place knew of one means nothing to the new one)
        self.me.ext = Default::default();
        self.axis = Axis::default();
        self.trace.moved(at, turn);
        self.snapped = [false; 2];
        self.era += 1.0;
        self.order = 2.0;
        let back = |g: &Gate, d: &Door| {
            let mut d = d.other_side(g);
            if d.kind > 3.5 && d.kind < 4.5 {
                d.wide *= 1.04;
            }
            (g.inverse(), d)
        };
        let (gate, door) = back(&g, &b.door);
        self.beyond = Some(Beyond { world: old, id: was, door, gate, behind: true, wide: door.wide, was: back(&b.was.0, &b.was.1) });
        self.changed = true;
        self.passed = 0.0;
        // (where there is no opening, nothing rushes past either)
        if b.door.kind > 0.5 {
            self.cues.push(Cue::Pass);
        }
    }
    /// What there is to be heard.
    pub fn heard(&self) -> Heard {
        let place = |w: &dyn World| places::ALL.iter().position(|n| *n == w.id()).unwrap_or(0) as u8;
        let me = self.me.at();
        let here = Scene { id: self.id, place: place(&*self.here), told: self.here.told(), at: me, rot: self.me.rot };
        let there = self.beyond.as_ref().filter(|b| b.door.open > 0.02 && b.door.kind < 5.5).map(|b| {
            let v = b.door.at - me;
            // (a ball or a pond is near when one is near its rim)
            let far = (v.length() - b.door.wide).max(0.0);
            let much = b.door.open * (b.door.wide / 2.0).min(1.0) / (1.0 + (far / 9.0).powi(2));
            (Scene { id: b.id, place: place(&*b.world), told: b.world.told(), at: b.gate.point(me), rot: b.gate.turn(self.me.rot) }, much.clamp(0.0, 1.0), self.me.rot.inverse() * v)
        });
        let up = self.me.ahead().dot(self.me.up.truncate().normalize_or(Vec3::Y));
        Heard { here, there, guide: self.guide.at, glow: self.guide.glow, mood: self.guide.mood, sung: self.song.voice(), look: up, speed: self.me.speed() / self.here.unit() * 7.0, still: self.still * self.trip, lids: self.here.over(), round: self.round, pause: 0.0, loud: 1.0 }
    }
    fn common(&self, f: &mut Frame, env: &[f32; 16], beat: f32) {
        f.dt = self.dt;
        f.now = self.now;
        f.still = self.still;
        f.trip = self.trip;
        f.axis = self.axis.at;
        f.axis_v = self.axis.speed;
        f.beat = beat;
        f.loud = env.iter().sum::<f32>() / 16.0;
        f.f4 = [self.era, 0.0];
        f.env = *env;
        (f.tan, f.lens) = self.lens;
        f.old = [0.0, 0.0, self.was_lens.0, self.was_lens.1];
        if let Some(b) = &self.beyond {
            f.gate = b.gate.rows();
            f.door = b.door.raw();
            f.gate_was = b.was.0.rows();
            f.gate_was[3] = b.was.1.at.extend(b.was.1.wide);
        }
    }
    /// Everything the chip needs for the next picture.
    pub fn shot(&mut self, env: &[f32; 16], beat: f32, scratch: impl FnOnce(&Shot)) {
        let mut f = Frame::default();
        self.common(&mut f, env, beat);
        sing::paint(&self.pulses, &mut f);
        self.guide.paint(&mut f);
        self.here.paint(&mut f);
        let mut step = Step { look: [self.hands.turn[0], self.hands.turn[1], 0.0], wish: self.hands.wish.to_array(), fast: if self.hands.fast { 1.9 } else { 1.0 }, ..Default::default() };
        self.here.step(&mut step);
        // (however slow the pictures are: a body that takes long steps trembles in corners)
        step.steps = (self.dt * 240.0 - 0.1).ceil().clamp(1.0, 10.0);
        step.order = self.order;
        if self.order == 3.0 {
            step.rot = self.stand.1;
        }
        if self.order == 4.0 {
            step.pos = self.stand.0.extend(step.pos.w);
        }
        if self.order == 1.0 {
            step.pos = self.stand.0.extend(step.pos.w);
            step.rot = self.stand.1;
        }
        self.order = 0.0;
        let melt = [0.05 * self.still * self.still * self.trip, if self.still > 0.0 { 1.0 - 0.6 * self.dt } else { (-6.0 * self.dt).exp() }, 0.05 * self.trip];
        let mut eye = Eye { melt, ..Default::default() };
        self.here.eye(&mut eye);
        self.shine = near(self.shine, eye.shine, 1.2, self.dt);
        eye.shine = self.shine;
        eye.lids = eye.lids.max(self.lids);
        if self.dim > 0.0 {
            // it is still there, but one looks at something nearer
            eye.near = 0.97 * self.dim;
            eye.exposure *= 1.0 - 0.50 * self.dim;
            eye.sharp *= 1.0 - self.dim;
            eye.veil = Vec4::new(0.006, 0.005, 0.011, 0.55 * self.dim);
        }
        self.motes.clear();
        self.here.motes(&mut self.motes);
        if self.guide.glow > 0.003 {
            let mut m = self.guide.mote(self.me.at());
            m.at = self.here.seen(self.me.at(), m.at);
            self.motes.push(m);
        }
        let other = self.beyond.as_ref().filter(|b| b.door.open > 0.0).map(|b| {
            let mut o = Frame::default();
            self.common(&mut o, env, beat);
            // (all of it where it will be when one goes through, or it would leap there)
            let there: Vec<Pulse> = self.pulses.iter().map(|p| Pulse { at: b.gate.carry(&b.door, p.at).0, speed: p.speed * b.gate.scale, ..*p }).collect();
            sing::paint(&there, &mut o);
            self.guide.paint(&mut o);
            o.guide[0] = b.gate.seen(&b.door, self.me.at(), self.guide.at).extend(self.guide.size * b.gate.scale);
            b.world.paint(&mut o);
            Place { name: b.world.name(), frame: o, field: false }
        });
        self.line.clear();
        self.bands.clear();
        self.here.bands(&mut self.line, &mut self.bands);
        let line = if self.line.is_empty() { None } else { Some(&self.line[..]) };
        scratch(&Shot { main: Place { name: self.here.name(), frame: f, field: self.here.field() }, other, step, eye, motes: &self.motes, line, bands: &self.bands, marks: &self.marks, cut: false });
        self.was_lens = self.lens;
        if let Some(b) = &mut self.beyond {
            b.was = (b.gate, b.door);
        }
    }
}
