//! A thin layer over Direct3D 11. Nearly everything one sees is computed by walking along a ray for every pixel, so there are
//! hardly any triangles: a picture is one place, sometimes a second one behind an opening, a few lights, and what the eye makes of it.
mod draw;
pub mod frame;
pub mod ink;
mod png;
mod setup;
pub use draw::*;
pub use frame::*;
pub use png::png;
pub use setup::*;

use std::collections::BTreeMap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::*;

fn make<T>(f: impl FnOnce(*mut Option<T>) -> Result<()>) -> Result<T> {
    let mut o = None;
    f(&mut o)?;
    o.ok_or_else(|| Error::from_hresult(E_FAIL))
}
type Srv = Option<ID3D11ShaderResourceView>;
type Rtv = Option<ID3D11RenderTargetView>;
type Uav = Option<ID3D11UnorderedAccessView>;

#[derive(Clone, Default)]
struct Tex {
    tex: Option<ID3D11Texture2D>,
    srv: Srv,
    rtv: Rtv,
    uav: Uav,
    w: u32,
    h: u32,
}
struct Swap {
    sc: IDXGISwapChain2,
    wait: HANDLE,
    tear: bool,
    /// so many pictures may wait for the screen
    queue: u32,
}
impl Drop for Swap {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.wait) };
    }
}
/// Parts of a picture whose time is measured.
pub const STEPS: [&str; 7] = ["you", "cone", "place", "other", "calm", "light", "screen"];
struct Timer {
    dj: ID3D11Query,
    at: Vec<ID3D11Query>,
    busy: bool,
}
/// Surfaces that depend on the size of the window.
struct Targets {
    cone: Tex,
    col: Tex,
    mov: Tex,
    far: Tex,
    ray: [Tex; 3],
    old: [Tex; 2],
    /// how far the picture has melted, what the eye has got used to
    melt: [Tex; 2],
    used: [Tex; 2],
    scene: Tex,
    shine: Vec<Tex>,
}
struct Programs {
    vs: BTreeMap<String, ID3D11VertexShader>,
    ps: BTreeMap<String, ID3D11PixelShader>,
    cs: BTreeMap<String, ID3D11ComputeShader>,
}
struct States {
    raster: ID3D11RasterizerState,
    depth: ID3D11DepthStencilState,
    /// as it is; light on top of light (or in front of it), for the first surface only; light on top everywhere; glass
    solid: ID3D11BlendState,
    first: ID3D11BlendState,
    add: ID3D11BlendState,
    over: ID3D11BlendState,
}
/// A buffer the processor writes and the shaders read.
struct Many {
    buf: ID3D11Buffer,
    srv: Srv,
    room: usize,
}
/// What is on the screen, on its way to the processor.
struct Big {
    at: ID3D11Texture2D,
    since: usize,
    w: u32,
    h: u32,
    got: Vec<u8>,
}
pub struct Gfx {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    swap: Option<Swap>,
    back: Tex,
    pub w: u32,
    pub h: u32,
    prog: Programs,
    st: States,
    smp: [Option<ID3D11SamplerState>; 4],
    cb: [ID3D11Buffer; 4],
    me: (ID3D11Buffer, Srv, Uav),
    news: Vec<(ID3D11Buffer, bool)>,
    /// what every place remembers: two of each, one to read and one to write
    field: [Tex; 2],
    noise: Srv,
    skin: Tex,
    /// the two substances the skin is made of; steps it still owes, whether it has begun
    grow: [Tex; 2],
    grow_owed: f32,
    grow_t: f32,
    pub(crate) album: (Option<ID3D11Texture2D>, Srv, Vec<Uav>),
    /// photographs on their way to the processor: where they lie meanwhile, which one it is, since which picture
    post: Option<ID3D11Texture2D>,
    posted: Option<(u32, usize)>,
    to_post: Vec<u32>,
    /// the same for the whole screen
    big: Option<Big>,
    motes: Many,
    line: Many,
    marks: Many,
    /// what letters are made of
    strokes: Many,
    t: Option<Targets>,
    timers: Vec<Timer>,
    /// number of the picture
    n: usize,
    /// share of the pixels that are computed, in each direction
    pub scale: f32,
    /// there is no last picture that could help
    fresh: bool,
    pub gpu_ms: f32,
    pub gpu_step: [f32; STEPS.len()],
    /// these two are about a picture they have not told of before
    pub gpu_new: bool,
    jitter: [f32; 2],
}
pub const ALBUM: (u32, u32, u32) = (640, 360, 16);
pub const FIELD: u32 = 512;
