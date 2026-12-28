//! Everything that is made once: the device, its programs, its surfaces.
use super::*;
use glam::{Vec3, Vec4};
use std::ffi::c_void;
use windows::core::Interface;

include!(concat!(env!("OUT_DIR"), "/shaders.rs"));

const HDR: DXGI_FORMAT = DXGI_FORMAT_R16G16B16A16_FLOAT;
const LIGHT: DXGI_FORMAT = DXGI_FORMAT_R11G11B10_FLOAT;

fn bits(l: &[D3D11_BIND_FLAG]) -> u32 {
    l.iter().map(|b| b.0 as u32).sum()
}
/// What a texture is for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum For {
    Draw,
    Compute,
    Both,
}
pub(super) fn texture(dev: &ID3D11Device, w: u32, h: u32, f: DXGI_FORMAT, what: For, mips: bool) -> Result<Tex> {
    let mut bind = vec![D3D11_BIND_SHADER_RESOURCE];
    if what != For::Compute || mips {
        bind.push(D3D11_BIND_RENDER_TARGET);
    }
    if what != For::Draw {
        bind.push(D3D11_BIND_UNORDERED_ACCESS);
    }
    let d = D3D11_TEXTURE2D_DESC {
        Width: w.max(1),
        Height: h.max(1),
        MipLevels: if mips { 0 } else { 1 },
        ArraySize: 1,
        Format: f,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: bits(&bind),
        MiscFlags: if mips { D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32 } else { 0 },
        ..Default::default()
    };
    unsafe {
        let tex = make(|p| dev.CreateTexture2D(&d, None, Some(p)))?;
        let srv = Some(make(|p| dev.CreateShaderResourceView(&tex, None, Some(p)))?);
        let rtv = if what != For::Compute { Some(make(|p| dev.CreateRenderTargetView(&tex, None, Some(p)))?) } else { None };
        let first = D3D11_UNORDERED_ACCESS_VIEW_DESC { Format: f, ViewDimension: D3D11_UAV_DIMENSION_TEXTURE2D, Anonymous: D3D11_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_UAV { MipSlice: 0 } } };
        let uav = if what != For::Draw { Some(make(|p| dev.CreateUnorderedAccessView(&tex, Some(&first), Some(p)))?) } else { None };
        Ok(Tex { tex: Some(tex), srv, rtv, uav, w: w.max(1), h: h.max(1) })
    }
}
/// A list the processor fills again for every picture.
fn many<T>(dev: &ID3D11Device, room: usize) -> Result<Many> {
    let one = size_of::<T>();
    let d = D3D11_BUFFER_DESC {
        ByteWidth: (one * room) as u32,
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: bits(&[D3D11_BIND_SHADER_RESOURCE]),
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        MiscFlags: D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0 as u32,
        StructureByteStride: one as u32,
    };
    let buf = make(|p| unsafe { dev.CreateBuffer(&d, None, Some(p)) })?;
    let srv = Some(make(|p| unsafe { dev.CreateShaderResourceView(&buf, None, Some(p)) })?);
    Ok(Many { buf, srv, room })
}
fn constants(dev: &ID3D11Device, size: usize) -> Result<ID3D11Buffer> {
    let d = D3D11_BUFFER_DESC { ByteWidth: size.next_multiple_of(16) as u32, Usage: D3D11_USAGE_DYNAMIC, BindFlags: bits(&[D3D11_BIND_CONSTANT_BUFFER]), CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32, ..Default::default() };
    let none = vec![0u8; d.ByteWidth as usize];
    let first = D3D11_SUBRESOURCE_DATA { pSysMem: none.as_ptr() as _, ..Default::default() };
    make(|p| unsafe { dev.CreateBuffer(&d, Some(&first), Some(p)) })
}
/// Four independent smooth noises that repeat after 32 cells, four samples to a cell.
fn noise_volume(dev: &ID3D11Device) -> Result<Srv> {
    const N: usize = 128;
    const C: i32 = 32;
    let h = |x: i32, y: i32, z: i32, k: u32| {
        let mut v = (x.rem_euclid(C) as u32).wrapping_mul(0x8da6b343) ^ (y.rem_euclid(C) as u32).wrapping_mul(0xd8163841) ^ (z.rem_euclid(C) as u32).wrapping_mul(0xcb1ab31f) ^ k.wrapping_mul(0x9e3779b9);
        v = (v ^ v >> 15).wrapping_mul(0x2c1b3c6d);
        v = (v ^ v >> 12).wrapping_mul(0x297a2d39);
        v ^ v >> 15
    };
    // directions spread evenly over a ball
    let dirs: Vec<Vec3> = (0..64).map(|i| {
        let (z, a) = (1.0 - (i as f32 + 0.5) / 32.0, i as f32 * 2.399_963);
        let r = (1.0 - z * z).sqrt();
        Vec3::new(r * a.cos(), r * a.sin(), z)
    }).collect();
    let one = |p: Vec3, k: u32| -> f32 {
        let i = p.floor();
        let f = p - i;
        let u = f * f * f * (f * (f * 6.0 - Vec3::splat(15.0)) + Vec3::splat(10.0));
        let (ix, iy, iz) = (i.x as i32, i.y as i32, i.z as i32);
        let g = |x: i32, y: i32, z: i32| dirs[(h(ix + x, iy + y, iz + z, k) & 63) as usize].dot(f - Vec3::new(x as f32, y as f32, z as f32));
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let e = |z| mix(mix(g(0, 0, z), g(1, 0, z), u.x), mix(g(0, 1, z), g(1, 1, z), u.x), u.y);
        mix(e(0), e(1), u.z)
    };
    let mut d = vec![[0i16; 4]; N * N * N];
    let layers: Vec<(usize, &mut [[i16; 4]])> = d.chunks_mut(N * N).enumerate().collect();
    let work = std::sync::Mutex::new(layers);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().min(12)) {
            s.spawn(|| {
                loop {
                    let Some((z, l)) = work.lock().unwrap().pop() else { return };
                    for (i, v) in l.iter_mut().enumerate() {
                        let p = Vec3::new((i % N) as f32, (i / N) as f32, z as f32) * (C as f32 / N as f32);
                        *v = std::array::from_fn(|k| (one(p, k as u32) * 1.55).clamp(-1.0, 1.0).mul_add(32767.0, 0.0) as i16);
                    }
                }
            });
        }
    });
    let n = N as u32;
    let desc = D3D11_TEXTURE3D_DESC { Width: n, Height: n, Depth: n, MipLevels: 1, Format: DXGI_FORMAT_R16G16B16A16_SNORM, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: bits(&[D3D11_BIND_SHADER_RESOURCE]), ..Default::default() };
    let init = D3D11_SUBRESOURCE_DATA { pSysMem: d.as_ptr() as _, SysMemPitch: n * 8, SysMemSlicePitch: n * n * 8 };
    unsafe {
        let t: ID3D11Texture3D = make(|p| dev.CreateTexture3D(&desc, Some(&init), Some(p)))?;
        Ok(Some(make(|p| dev.CreateShaderResourceView(&t, None, Some(p)))?))
    }
}
/// Every program there is, by its name.
pub type Codes = BTreeMap<String, Vec<u8>>;
pub fn built_in() -> Codes {
    SHADERS.iter().map(|(n, b)| (n.to_string(), b.to_vec())).collect()
}
impl Programs {
    fn new(dev: &ID3D11Device, codes: &Codes) -> Result<Programs> {
        let mut p = Programs { vs: BTreeMap::new(), ps: BTreeMap::new(), cs: BTreeMap::new() };
        for (n, b) in codes {
            let entry = n.split('.').nth(1).unwrap_or("");
            unsafe {
                if entry.starts_with("vs_") {
                    p.vs.insert(n.clone(), make(|p| dev.CreateVertexShader(b, None, Some(p)))?);
                } else if entry.starts_with("ps_") {
                    p.ps.insert(n.clone(), make(|p| dev.CreatePixelShader(b, None, Some(p)))?);
                } else {
                    p.cs.insert(n.clone(), make(|p| dev.CreateComputeShader(b, None, Some(p)))?);
                }
            }
        }
        Ok(p)
    }
}
impl States {
    fn new(dev: &ID3D11Device) -> Result<States> {
        let r = D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: true.into(), ..Default::default() };
        let blend = |dst: Option<D3D11_BLEND>, all: bool| {
            let mut d = D3D11_BLEND_DESC { IndependentBlendEnable: true.into(), ..Default::default() };
            for (i, t) in d.RenderTarget.iter_mut().enumerate() {
                *t = D3D11_RENDER_TARGET_BLEND_DESC {
                    BlendEnable: (dst.is_some() && (i == 0 || all)).into(),
                    SrcBlend: D3D11_BLEND_ONE,
                    DestBlend: dst.unwrap_or(D3D11_BLEND_ZERO),
                    BlendOp: D3D11_BLEND_OP_ADD,
                    SrcBlendAlpha: D3D11_BLEND_ONE,
                    DestBlendAlpha: dst.map_or(D3D11_BLEND_ZERO, |d| if d == D3D11_BLEND_INV_SRC_ALPHA { d } else { D3D11_BLEND_ONE }),
                    BlendOpAlpha: D3D11_BLEND_OP_ADD,
                    RenderTargetWriteMask: 15,
                };
            }
            make(|p| unsafe { dev.CreateBlendState(&d, Some(p)) })
        };
        Ok(States {
            raster: make(|p| unsafe { dev.CreateRasterizerState(&r, Some(p)) })?,
            depth: make(|p| unsafe { dev.CreateDepthStencilState(&D3D11_DEPTH_STENCIL_DESC::default(), Some(p)) })?,
            solid: blend(None, false)?,
            first: blend(Some(D3D11_BLEND_INV_SRC_ALPHA), false)?,
            add: blend(Some(D3D11_BLEND_ONE), true)?,
            over: blend(Some(D3D11_BLEND_INV_SRC_ALPHA), true)?,
        })
    }
}
impl Targets {
    fn new(dev: &ID3D11Device, w: u32, h: u32) -> Result<Targets> {
        use For::*;
        let t = |w: u32, h: u32, f, what| texture(dev, w, h, f, what, false);
        let two = |w: u32, h: u32, f, what| -> Result<[Tex; 2]> { Ok([t(w, h, f, what)?, t(w, h, f, what)?]) };
        Ok(Targets {
            cone: t(w.div_ceil(8) + 1, h.div_ceil(8) + 1, DXGI_FORMAT_R32_FLOAT, Draw)?,
            col: t(w, h, HDR, Draw)?,
            mov: t(w, h, DXGI_FORMAT_R16G16_FLOAT, Draw)?,
            far: t(w, h, DXGI_FORMAT_R32_FLOAT, Draw)?,
            ray: [t(w, h, DXGI_FORMAT_R32G32B32A32_FLOAT, Compute)?, t(w, h, DXGI_FORMAT_R32G32B32A32_FLOAT, Compute)?, t(w, h, HDR, Compute)?],
            old: two(w, h, HDR, Draw)?,
            melt: two(w / 4, h / 4, DXGI_FORMAT_R16G16_FLOAT, Draw)?,
            used: two(w / 8, h / 8, LIGHT, Draw)?,
            scene: t(w, h, HDR, Draw)?,
            shine: (1..=7).map(|i| t((w >> i).max(2), (h >> i).max(2), LIGHT, Draw)).collect::<Result<_>>()?,
        })
    }
}
impl Gfx {
    /// With a window it shows pictures there; without one it only draws into memory.
    pub fn new(hwnd: Option<HWND>, w: u32, h: u32, codes: &Codes) -> Result<Gfx> {
        unsafe {
            let f: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let adapter: Option<IDXGIAdapter> = f.cast::<IDXGIFactory6>().ok().and_then(|f| f.EnumAdapterByGpuPreference(0, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE).ok());
            let (mut dev, mut ctx) = (None, None);
            // --strict: Windows itself looks over our shoulder
            let how = if cfg!(feature = "lab") && crate::args::flag("--strict") { D3D11_CREATE_DEVICE_DEBUG } else { D3D11_CREATE_DEVICE_FLAG(0) };
            let mut go = |a: Option<&IDXGIAdapter>, t: D3D_DRIVER_TYPE| D3D11CreateDevice(a, t, HMODULE::default(), how, Some(&[D3D_FEATURE_LEVEL_11_0]), D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx));
            // (--soft: without a graphics card. It does as it is told, whatever people have told the driver of theirs)
            let first = if cfg!(feature = "lab") && crate::args::flag("--soft") { go(None, D3D_DRIVER_TYPE_WARP) } else if adapter.is_some() { go(adapter.as_ref(), D3D_DRIVER_TYPE_UNKNOWN) } else { go(None, D3D_DRIVER_TYPE_HARDWARE) };
            if first.is_err() && go(None, D3D_DRIVER_TYPE_HARDWARE).is_err() {
                go(None, D3D_DRIVER_TYPE_WARP)?;
            }
            let (Some(dev), Some(ctx)): (Option<ID3D11Device>, Option<ID3D11DeviceContext>) = (dev, ctx) else { return Err(E_FAIL.into()) };
            let sm = |f: D3D11_FILTER, a: D3D11_TEXTURE_ADDRESS_MODE| {
                let d = D3D11_SAMPLER_DESC { Filter: f, AddressU: a, AddressV: a, AddressW: a, ComparisonFunc: D3D11_COMPARISON_NEVER, MaxLOD: f32::MAX, MaxAnisotropy: 8, ..Default::default() };
                make(|p| dev.CreateSamplerState(&d, Some(p))).map(Some)
            };
            let smp = [
                sm(D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_TEXTURE_ADDRESS_CLAMP)?,
                sm(D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_TEXTURE_ADDRESS_WRAP)?,
                sm(D3D11_FILTER_ANISOTROPIC, D3D11_TEXTURE_ADDRESS_WRAP)?,
                sm(D3D11_FILTER_MIN_MAG_MIP_POINT, D3D11_TEXTURE_ADDRESS_CLAMP)?,
            ];
            let timers = (0..5)
                .map(|_| {
                    let q = |t: D3D11_QUERY| make(|p| dev.CreateQuery(&D3D11_QUERY_DESC { Query: t, MiscFlags: 0 }, Some(p)));
                    Ok(Timer { dj: q(D3D11_QUERY_TIMESTAMP_DISJOINT)?, at: (0..=STEPS.len()).map(|_| q(D3D11_QUERY_TIMESTAMP)).collect::<Result<_>>()?, busy: false })
                })
                .collect::<Result<Vec<_>>>()?;
            // whoever looks: one record, written by a shader, read by all of them, and copied back for the processor
            let one = size_of::<Me>() as u32;
            let d = D3D11_BUFFER_DESC { ByteWidth: one, Usage: D3D11_USAGE_DEFAULT, BindFlags: bits(&[D3D11_BIND_SHADER_RESOURCE, D3D11_BIND_UNORDERED_ACCESS]), MiscFlags: D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0 as u32, StructureByteStride: one, ..Default::default() };
            let start = [Me::default()];
            let init = D3D11_SUBRESOURCE_DATA { pSysMem: start.as_ptr() as _, ..Default::default() };
            let buf: ID3D11Buffer = make(|p| dev.CreateBuffer(&d, Some(&init), Some(p)))?;
            let me = (buf.clone(), Some(make(|p| dev.CreateShaderResourceView(&buf, None, Some(p)))?), Some(make(|p| dev.CreateUnorderedAccessView(&buf, None, Some(p)))?));
            let d = D3D11_BUFFER_DESC { ByteWidth: one, Usage: D3D11_USAGE_STAGING, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default() };
            let news = (0..5).map(|_| Ok((make(|p| dev.CreateBuffer(&d, None, Some(p)))?, false))).collect::<Result<Vec<_>>>()?;
            let field = || texture(&dev, FIELD, FIELD, HDR, For::Compute, false);
            // what one has seen
            let (aw, ah, an) = ALBUM;
            let d = D3D11_TEXTURE2D_DESC { Width: aw, Height: ah, MipLevels: 1, ArraySize: an, Format: DXGI_FORMAT_R8G8B8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: bits(&[D3D11_BIND_SHADER_RESOURCE, D3D11_BIND_UNORDERED_ACCESS]), ..Default::default() };
            let at: ID3D11Texture2D = make(|p| dev.CreateTexture2D(&d, None, Some(p)))?;
            let av = Some(make(|p| dev.CreateShaderResourceView(&at, None, Some(p)))?);
            let au = (0..an)
                .map(|i| {
                    let v = D3D11_UNORDERED_ACCESS_VIEW_DESC { Format: d.Format, ViewDimension: D3D11_UAV_DIMENSION_TEXTURE2DARRAY, Anonymous: D3D11_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2DArray: D3D11_TEX2D_ARRAY_UAV { MipSlice: 0, FirstArraySlice: i, ArraySize: 1 } } };
                    make(|p| dev.CreateUnorderedAccessView(&at, Some(&v), Some(p))).map(Some)
                })
                .collect::<Result<Vec<_>>>()?;
            let mut g = Gfx {
                prog: Programs::new(&dev, codes)?,
                st: States::new(&dev)?,
                smp,
                cb: [constants(&dev, size_of::<Frame>())?, constants(&dev, size_of::<Pass>())?, constants(&dev, size_of::<Step>())?, constants(&dev, size_of::<Frame>())?],
                me,
                news,
                field: [field()?, field()?],
                noise: noise_volume(&dev)?,
                skin: texture(&dev, 512, 512, HDR, For::Both, true)?,
                grow: [texture(&dev, 512, 512, DXGI_FORMAT_R32G32_FLOAT, For::Compute, false)?, texture(&dev, 512, 512, DXGI_FORMAT_R32G32_FLOAT, For::Compute, false)?],
                grow_owed: 0.0,
                grow_t: 0.0,
                album: (Some(at), av, au),
                post: {
                    let d = D3D11_TEXTURE2D_DESC { ArraySize: 1, Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..d };
                    Some(make(|p| dev.CreateTexture2D(&d, None, Some(p)))?)
                },
                posted: None,
                to_post: vec![],
                big: None,
                motes: many::<Mote>(&dev, 4096)?,
                line: many::<Vec4>(&dev, 1 << 17)?,
                marks: many::<Mark>(&dev, 8192)?,
                strokes: many::<[f32; 8]>(&dev, ink::strokes().len())?,
                t: None,
                timers,
                n: 0,
                scale: 0.67,
                fresh: true,
                gpu_ms: 0.0,
                gpu_step: [0.0; STEPS.len()],
                gpu_new: false,
                jitter: [0.0; 2],
                swap: None,
                back: Tex::default(),
                w: w.max(8),
                h: h.max(8),
                dev,
                ctx,
            };
            if let Some(hwnd) = hwnd {
                let mut tear = windows::core::BOOL(0);
                if let Ok(f5) = f.cast::<IDXGIFactory5>() {
                    let _ = f5.CheckFeatureSupport(DXGI_FEATURE_PRESENT_ALLOW_TEARING, &mut tear as *mut _ as *mut c_void, 4);
                }
                let sd = DXGI_SWAP_CHAIN_DESC1 {
                    Width: g.w,
                    Height: g.h,
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 3,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                    Scaling: DXGI_SCALING_STRETCH,
                    Flags: Self::flags(tear.as_bool()),
                    ..Default::default()
                };
                let sc: IDXGISwapChain2 = f.CreateSwapChainForHwnd(&g.dev, hwnd, &sd, None, None)?.cast()?;
                let _ = f.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER | DXGI_MWA_NO_WINDOW_CHANGES);
                sc.SetMaximumFrameLatency(1)?;
                g.swap = Some(Swap { wait: sc.GetFrameLatencyWaitableObject(), sc, tear: tear.as_bool(), queue: 1 });
            }
            g.fill_many(&g.strokes, ink::strokes());
            g.surfaces()?;
            // (it has been growing for a while when one first sees it)
            g.live(0.0, 2600, true);
            Ok(g)
        }
    }
    fn flags(tear: bool) -> u32 {
        (DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 | if tear { DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING.0 } else { 0 }) as u32
    }
    fn surfaces(&mut self) -> Result<()> {
        self.back = if let Some(s) = &self.swap {
            unsafe {
                let tex: ID3D11Texture2D = s.sc.GetBuffer(0)?;
                let rtv = Some(make(|p| self.dev.CreateRenderTargetView(&tex, None, Some(p)))?);
                Tex { tex: Some(tex), rtv, w: self.w, h: self.h, ..Default::default() }
            }
        } else {
            texture(&self.dev, self.w, self.h, DXGI_FORMAT_R8G8B8A8_UNORM, For::Draw, false)?
        };
        let t = Targets::new(&self.dev, self.w, self.h)?;
        // (nothing is written to these before the first opening. A graphics card really hands out memory only when it is used for the
        // first time, and for this much of it that takes longer than a picture may: so it happens now, not in front of the opening)
        for u in t.ray.iter().filter_map(|r| r.uav.as_ref()) {
            unsafe { self.ctx.ClearUnorderedAccessViewFloat(u, &[0.0; 4]) };
        }
        self.t = Some(t);
        self.fresh = true;
        Ok(())
    }
    /// False when the graphics driver went away.
    #[must_use]
    pub fn resize(&mut self, w: u32, h: u32) -> bool {
        if w < 8 || h < 8 || (w == self.w && h == self.h) {
            return self.t.is_some();
        }
        (self.w, self.h) = (w, h);
        self.back = Tex::default();
        self.t = None;
        unsafe {
            self.ctx.ClearState();
            self.ctx.Flush();
            if let Some(s) = &self.swap
                && s.sc.ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(Self::flags(s.tear) as i32)).is_err()
            {
                return false;
            }
        }
        self.surfaces().is_ok()
    }
    /// Draws something very small that nobody sees. Graphics drivers finish a program only when it is used for the first time, and
    /// that takes long enough to be noticed: so everything is used once before anybody looks.
    pub fn rehearse(&mut self, f: impl FnOnce(&mut Gfx)) -> Result<()> {
        let (w, h) = (self.w, self.h);
        let (back, t) = (std::mem::take(&mut self.back), self.t.take());
        (self.w, self.h) = (64, 40);
        self.back = texture(&self.dev, 64, 40, DXGI_FORMAT_R8G8B8A8_UNORM, For::Draw, false)?;
        self.t = Some(Targets::new(&self.dev, 64, 40)?);
        f(self);
        (self.w, self.h, self.back, self.t) = (w, h, back, t);
        for n in &mut self.news {
            n.1 = false;
        }
        // (how long those small ones took says nothing about the real ones)
        for t in &mut self.timers {
            t.busy = false;
        }
        (self.gpu_ms, self.gpu_step, self.gpu_new) = (0.0, [0.0; STEPS.len()], false);
        self.fresh = true;
        Ok(())
    }
    /// `--strict`: what Windows had to complain about since the last time, and how often.
    #[cfg(feature = "lab")]
    pub fn complaints(&self) -> Vec<(String, usize)> {
        let mut all: BTreeMap<String, usize> = BTreeMap::new();
        if let Ok(q) = self.dev.cast::<ID3D11InfoQueue>() {
            unsafe {
                for i in 0..q.GetNumStoredMessages() {
                    let mut n = 0;
                    let _ = q.GetMessage(i, None, &mut n);
                    let mut b = vec![0u64; n.div_ceil(8)];
                    if q.GetMessage(i, Some(b.as_mut_ptr() as _), &mut n).is_ok() {
                        // SAFETY: Windows wrote a message there, and the text it points to is in the same piece of memory
                        let m = &*(b.as_ptr() as *const D3D11_MESSAGE);
                        let text = std::slice::from_raw_parts(m.pDescription, m.DescriptionByteLength.saturating_sub(1));
                        *all.entry(String::from_utf8_lossy(text).into_owned()).or_default() += 1;
                    }
                }
                q.ClearStoredMessages();
            }
        }
        all.into_iter().collect()
    }
    /// Who goes first when several programs want the graphics chip: -7 last, 7 first.
    pub fn rank(&self, n: i32) -> bool {
        self.dev.cast::<IDXGIDevice>().is_ok_and(|d| unsafe { d.SetGPUThreadPriority(n) }.is_ok())
    }
}
