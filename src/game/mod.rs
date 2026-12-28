//! The game itself: which place one is in, what is behind the next opening, who else is there.
mod door;
mod guide;
mod journey;
mod lost;
pub mod places;
mod sing;
pub mod trace;

pub use door::{Door, Gate};
pub use guide::Guide;
pub use journey::Journey;
pub use sing::{MOTIF, Pulse, Song};
pub use trace::Trace;

use crate::gfx::{Band, Eye, Frame, Me, Mote, Step};
use glam::{Quat, Vec3, Vec4};

/// What the hands do in one picture, whatever they hold.
#[derive(Clone, Copy, Default, Debug)]
pub struct Hands {
    /// right and up, in radians
    pub turn: [f32; 2],
    /// right, up, ahead
    pub wish: Vec3,
    pub fast: bool,
    /// the voice: held or not
    pub sing: bool,
    /// along the hidden direction: steps of the wheel since the last picture, and a key that is held
    pub notch: f32,
    pub push: f32,
}
impl Hands {
    pub fn idle(&self) -> bool {
        self.turn[0].abs() + self.turn[1].abs() < 1e-5 && self.wish == Vec3::ZERO && !self.sing && self.notch == 0.0 && self.push == 0.0
    }
}
/// What something wants to be heard as. The sound thread makes of it whatever fits the music.
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    /// a step of the scale (0 is the tonic, 5 or 7 an octave, whatever the place says), how loud, where from, which voice
    Note { step: i32, loud: f32, at: Vec3, voice: Voice },
    /// something opens, 0..1 how large it is
    Open(f32),
    /// one goes through
    Pass,
    /// a small sound of the menu: 0 something is looked at, 1 something is chosen, 2 back
    Tap(u8),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Voice {
    Guide,
    Bell,
    Glass,
    Pluck,
    Low,
}
/// The hidden direction: a wheel with some weight to it.
#[derive(Clone, Copy, Default)]
pub struct Axis {
    pub at: f32,
    pub speed: f32,
    pub want: f32,
}
/// What the wheel moves also moves by itself, until somebody turns it: whoever only follows the light must not stand in the same picture
/// for a minute. And again when they have let go of it for a while, or trying it once would stop everything for good.
#[derive(Default)]
pub struct Tide {
    /// somebody has turned the wheel in this place, and how long ago
    mine: bool,
    alone: f32,
    speed: f32,
}
impl Tide {
    /// `to`: where it goes. `fast`: how far in a second at most. `wait`: for so long it leaves the wheel to whoever has turned it.
    pub fn tick(&mut self, c: &mut Ctx, to: f32, fast: f32, wait: f32) {
        self.alone += c.dt;
        if c.hands.notch != 0.0 || c.hands.push != 0.0 {
            (self.mine, self.alone) = (true, 0.0);
        }
        let fast = if self.mine && self.alone < wait { 0.0 } else { fast };
        self.speed = near(self.speed, (to - c.axis.want).clamp(-fast, fast), 1.0, c.dt);
        c.axis.want += self.speed * c.dt;
    }
}
/// What a place gets to know in every picture.
pub struct Ctx<'a> {
    pub dt: f32,
    /// seconds since the game began
    pub now: f32,
    /// whoever looks, a few pictures late, in the numbers of this place
    pub me: Me,
    pub hands: Hands,
    /// nobody is here yet: one looks in from outside
    pub outside: bool,
    pub guide: &'a mut Guide,
    pub pulses: &'a mut Vec<Pulse>,
    pub axis: &'a mut Axis,
    pub cues: &'a mut Vec<Cue>,
    pub env: &'a [f32; 16],
    pub beat: f32,
    pub still: f32,
    /// something was sung since the last picture: which step of the scale
    pub sung: Option<i32>,
    /// turn whoever looks around the middle of this place, from this picture on
    pub twist: &'a mut Option<Quat>,
    /// make everything so many times as large, and whoever looks with it
    pub zoom: &'a mut Option<f32>,
    /// the way one has come
    pub trace: &'a Trace,
}
pub trait World {
    /// the name of its shader
    fn name(&self) -> &'static str;
    /// its own name, if another place uses the same shader
    fn id(&self) -> &'static str {
        self.name()
    }
    /// 0 .. 1: everything is over
    fn over(&self) -> f32 {
        0.0
    }
    /// Where one stands at first, when one does not come through an opening. For the lab and for going on where one stopped.
    fn start(&self) -> (Vec3, Quat);
    fn tick(&mut self, c: &mut Ctx);
    /// its numbers for the shader
    fn paint(&self, f: &mut Frame);
    /// its numbers for the music (`audio/scores.rs` says what they mean)
    fn told(&self) -> [f32; 16] {
        [0.0; 16]
    }
    /// how one moves here
    fn step(&self, _s: &mut Step) {}
    /// how far one gets in a second
    fn unit(&self) -> f32 {
        7.0
    }
    /// stretches of `way` that are drawn as bands of light
    fn bands(&self, _way: &mut Vec<Vec4>, _bands: &mut Vec<Band>) {}
    /// this is worth a photograph
    fn moment(&self) -> bool {
        false
    }
    fn wants(&self) -> Want {
        Want::Nothing
    }
    fn eye(&self, _e: &mut Eye) {}
    fn field(&self) -> bool {
        false
    }
    fn motes(&self, _out: &mut Vec<Mote>) {}
    /// where something seems to be: elsewhere than it is, if light goes another way than numbers do
    fn seen(&self, _eye: Vec3, at: Vec3) -> Vec3 {
        at
    }
    /// the opening to the next place, once there is one
    fn door(&self) -> Option<Door> {
        None
    }
    /// where whoever comes from the last place steps out, and which way it leads
    fn arrival(&self) -> (Vec3, Quat) {
        self.start()
    }
    /// which place comes after it
    fn next(&self) -> Option<&'static str> {
        None
    }
}

// ---- small helpers everybody needs
/// Towards a goal, by a share that does not depend on how many pictures there are.
pub fn near(a: f32, b: f32, rate: f32, dt: f32) -> f32 {
    b + (a - b) * (-rate * dt).exp()
}
/// Whatever is struck swells quickly, but never from one picture to the next. `owed`: how much is still to come.
pub fn swell(v: &mut f32, owed: &mut f32, dt: f32) {
    let k = owed.min(dt * 11.0);
    *v += k;
    *owed -= k;
}
pub fn near3(a: Vec3, b: Vec3, rate: f32, dt: f32) -> Vec3 {
    b + (a - b) * (-rate * dt).exp()
}
pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
pub fn ease_in(a: f32, b: f32, x: f32) -> f32 {
    ease((x - a) / (b - a))
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// The same colours as in the shaders: lightness 0..1, strength 0..0.3, hue in turns. As light.
pub fn lch(l: f32, c: f32, h: f32) -> Vec3 {
    let (s, k) = (h * std::f32::consts::TAU).sin_cos();
    let (a, b) = (c * k, c * s);
    let (x, y, z) = (l + 0.396_337_78 * a + 0.215_803_76 * b, l - 0.105_561_346 * a - 0.063_854_17 * b, l - 0.089_484_18 * a - 1.291_485_5 * b);
    let (x, y, z) = (x * x * x, y * y * y, z * z * z);
    Vec3::new(4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_93 * z, -1.268_438 * x + 2.609_757_4 * y - 0.341_319_4 * z, -0.004_196_086 * x - 0.703_418_6 * y + 1.707_614_7 * z).max(Vec3::ZERO)
}
/// What would help one to get on here, if one has not found out by oneself.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Want {
    #[default]
    Nothing,
    Look,
    Fly,
    Sing,
    /// along the hidden direction
    Turn,
}
/// A chain of numbers nobody can foresee, but always the same one.
#[derive(Clone)]
pub struct Dice(pub u32);
impl Dice {
    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(747796405).wrapping_add(2891336453);
        let v = ((self.0 >> ((self.0 >> 28) + 4)) ^ self.0).wrapping_mul(277803737);
        ((v >> 22) ^ v) as f32 / 4294967296.0
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    pub fn ball(&mut self) -> Vec3 {
        loop {
            let v = Vec3::new(self.between(-1.0, 1.0), self.between(-1.0, 1.0), self.between(-1.0, 1.0));
            if v.length_squared() <= 1.0 {
                return v;
            }
        }
    }
}
