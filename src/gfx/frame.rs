//! What the shaders know. Mirrors `shaders/lib/frame.hlsli` and the `Step` block of `shaders/lib/entry.hlsli`.
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3, Vec4};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Frame {
    pub time: f32,
    pub dt: f32,
    pub now: f32,
    pub number: f32,
    pub res: [f32; 2],
    pub ires: [f32; 2],
    pub jitter: [f32; 2],
    pub tan: f32,
    pub lens: f32,
    pub still: f32,
    pub trip: f32,
    pub axis: f32,
    pub axis_v: f32,
    pub beat: f32,
    pub loud: f32,
    pub f4: [f32; 2],
    /// the last picture's jitter, tan and lens
    pub old: [f32; 4],
    pub env: [f32; 16],
    pub pulse: [Vec4; 8],
    pub pulse_c: [Vec4; 8],
    /// the same: colour and strength in one, and how far it has come
    pub pulse_l: [Vec4; 8],
    pub guide: [Vec4; 8],
    pub w: [Vec4; 48],
    pub gate: [Vec4; 4],
    pub door: [Vec4; 4],
    /// the way through in the last picture, and the middle of the opening and its size
    pub gate_was: [Vec4; 4],
}
impl Default for Frame {
    fn default() -> Frame {
        let mut f = Frame::zeroed();
        f.tan = 0.72;
        f.lens = 0.35;
        f.old = [0.0, 0.0, 0.72, 0.35];
        f.pulse = [Vec4::new(0.0, 0.0, 0.0, -1.0); 8];
        f.gate = [Vec4::X, Vec4::Y, Vec4::Z, Vec4::ZERO];
        f.gate_was = f.gate;
        f
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Pass {
    pub a: [Vec4; 4],
}
/// How the chip moves whoever looks.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Step {
    /// yaw, pitch, roll in this picture
    pub look: [f32; 3],
    /// 0 nothing, 1 stand at `pos`, 2 go through the gate, 3 turn everything by `rot`, 4 make everything `pos.x` times as large
    pub order: f32,
    /// right, up, ahead
    pub wish: [f32; 3],
    pub fast: f32,
    pub speed: f32,
    /// how quickly the speed is reached, and how quickly one stops (1/s)
    pub grip: f32,
    pub drag: f32,
    pub radius: f32,
    /// m/s²; 0: swimming or flying
    pub weight: f32,
    pub hover: f32,
    pub spring: f32,
    /// 0 fixed, 1 away from the surface, 2 no up at all
    pub ups: f32,
    pub pos: Vec4,
    pub rot: Quat,
    pub up: Vec3,
    /// how quickly the eye rights itself (1/s)
    pub right: f32,
    pub steps: f32,
    pub asks: f32,
    /// upwards push of the jump key, m/s²
    pub lift: f32,
    /// speed along the fourth direction, for places that have one
    pub hidden: f32,
    pub ask: [Vec4; 8],
}
impl Default for Step {
    fn default() -> Step {
        let mut s = Step::zeroed();
        (s.fast, s.speed, s.grip, s.drag, s.radius) = (1.0, 5.0, 5.0, 2.2, 0.35);
        (s.hover, s.spring, s.right, s.steps) = (1.6, 6.0, 5.0, 1.0);
        (s.rot, s.up) = (Quat::IDENTITY, Vec3::Y);
        s
    }
}
/// Whoever looks, as the chip knows them.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Me {
    pub pos: Vec4,
    pub rot: Quat,
    pub vel: Vec4,
    pub was: Vec4,
    pub was_rot: Quat,
    /// which way is up, and how far the nearest surface is
    pub up: Vec4,
    /// what the middle of the view rests on, and how far away it is
    pub gaze: Vec4,
    pub ext: [Vec4; 4],
    pub probe: [Vec4; 8],
}
impl Default for Me {
    fn default() -> Me {
        Me { rot: Quat::IDENTITY, was_rot: Quat::IDENTITY, up: Vec4::Y, ..Me::zeroed() }
    }
}
impl Me {
    pub fn at(&self) -> Vec3 {
        self.pos.truncate()
    }
    pub fn ahead(&self) -> Vec3 {
        self.rot * Vec3::Z
    }
    pub fn speed(&self) -> f32 {
        self.vel.truncate().length()
    }
}
