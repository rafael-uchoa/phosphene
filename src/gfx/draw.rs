//! One picture, from beginning to end.
use super::*;
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};
use std::ffi::c_void;
use windows::Win32::System::Threading::WaitForSingleObjectEx;

/// A spark, a grain of pollen, the core of a being: light at a place, always turned towards whoever looks.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Mote {
    pub at: Vec3,
    pub size: f32,
    pub col: Vec3,
    /// 0 soft dot, 1 star, 2 a being (`seed` tells which)
    pub kind: f32,
    pub seed: f32,
    pub mood: f32,
    pub voice: f32,
    pub turn: f32,
}
/// A stroke, a box, a ring, a photograph or a letter on the screen. In pixels.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Mark {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub width: f32,
    pub soft: f32,
    /// 0 line, 1 box, 2 ring, 3 photograph, 4 letter (`ink`)
    pub kind: f32,
    pub more: f32,
    pub col: Vec4,
}
/// A stretch of `line` that is drawn as a band of light.
#[derive(Clone, Copy, Default)]
pub struct Band {
    pub first: u32,
    pub n: u32,
    pub width: f32,
    pub bright: f32,
    pub hue: f32,
    /// how much the hue changes from one point to the next
    pub turn: f32,
    /// so many pieces are drawn between two points (it is a curve through all of them). 0 is 1
    pub fine: u32,
    /// where it turns back within its own width there is a round spot on every so many-th piece instead. 0: a ribbon everywhere
    pub round: u32,
    /// so many points on is decided whether it turns back
    pub over: f32,
    /// first and last point of the line it is a part of. The same: there is no more of it
    pub all: (u32, u32),
}
impl Band {
    /// For one with its points that far from each other: round where it turns towards the eye and back.
    pub fn rounded(mut self, step: f32) -> Band {
        let step = step.max(1e-3);
        self.round = ((self.width * 0.3 * self.fine.max(1) as f32 / step) as u32).clamp(1, 64);
        self.over = 3.0 * self.width.sqrt() / step;
        self
    }
}
pub struct Place<'a> {
    pub name: &'a str,
    pub frame: Frame,
    /// it has a `cs_field`
    pub field: bool,
}
/// What the eye makes of it.
#[derive(Clone, Copy)]
pub struct Eye {
    pub shine: f32,
    pub exposure: f32,
    pub sharp: f32,
    /// 1: shut
    pub lids: f32,
    /// 1: one looks at something nearer, and everything else is out of focus
    pub near: f32,
    /// a colour over everything, and how much of it
    pub veil: Vec4,
    /// melting: how fast, how much of it stays, how far at most
    pub melt: [f32; 3],
    /// what was bright stays as a shadow in the dark
    pub after: f32,
}
impl Default for Eye {
    fn default() -> Eye {
        Eye { shine: 0.08, exposure: 1.0, sharp: 0.35, lids: 0.0, near: 0.0, veil: Vec4::ZERO, melt: [0.0, 0.0, 0.03], after: 0.0 }
    }
}
pub struct Shot<'a> {
    pub main: Place<'a>,
    /// what one sees through an opening in the first one
    pub other: Option<Place<'a>>,
    pub step: Step,
    pub eye: Eye,
    pub motes: &'a [Mote],
    pub line: Option<&'a [Vec4]>,
    pub bands: &'a [Band],
    pub marks: &'a [Mark],
    /// nothing in the last picture helps with this one
    pub cut: bool,
}
fn raw<T: Copy>(d: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(d as *const T as *const u8, size_of::<T>()) }
}
fn halton(mut i: usize, b: usize) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}
impl Gfx {
    fn fill(&self, b: &ID3D11Buffer, d: &[u8]) {
        unsafe {
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            if self.ctx.Map(b, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m)).is_ok() {
                std::ptr::copy_nonoverlapping(d.as_ptr(), m.pData as *mut u8, d.len());
                self.ctx.Unmap(b, 0);
            }
        }
    }
    pub(super) fn fill_many<T: Copy>(&self, b: &Many, d: &[T]) -> u32 {
        let n = d.len().min(b.room);
        if n > 0 {
            self.fill(&b.buf, unsafe { std::slice::from_raw_parts(d.as_ptr() as *const u8, n * size_of::<T>()) });
        }
        n as u32
    }
    fn pass(&self, a: [Vec4; 4]) {
        self.fill(&self.cb[1], raw(&Pass { a }));
    }
    fn srv(&self, from: u32, l: &[Srv]) {
        unsafe { self.ctx.PSSetShaderResources(from, Some(l)) };
    }
    fn cs_srv(&self, from: u32, l: &[Srv]) {
        unsafe { self.ctx.CSSetShaderResources(from, Some(l)) };
    }
    fn view(&self, w: f32, h: f32) {
        unsafe { self.ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: w, Height: h, MinDepth: 0.0, MaxDepth: 1.0 }])) };
    }
    fn compute(&self, name: &str, to: &Uav, x: u32, y: u32) {
        unsafe {
            let Some(p) = self.prog.cs.get(name) else { return };
            self.ctx.CSSetShader(p, None);
            self.ctx.CSSetUnorderedAccessViews(0, 1, Some(to), None);
            self.ctx.Dispatch(x, y, 1);
            self.ctx.CSSetUnorderedAccessViews(0, 1, Some(&None), None);
        }
    }
    /// One triangle over everything.
    fn full(&self, ps: &str, to: &[Rtv], blend: &ID3D11BlendState, w: u32, h: u32) {
        unsafe {
            let Some(p) = self.prog.ps.get(ps) else { return };
            self.ctx.OMSetRenderTargets(Some(to), None);
            self.ctx.OMSetBlendState(blend, None, u32::MAX);
            self.view(w as f32, h as f32);
            self.ctx.PSSetShader(p, None);
            self.ctx.Draw(3, 0);
        }
    }
    /// Lets the living patterns grow for so many steps.
    pub(super) fn live(&mut self, dt: f32, steps: usize, begin: bool) {
        self.grow_t += dt;
        let t = self.grow_t;
        unsafe { self.ctx.CSSetConstantBuffers(1, Some(&[Some(self.cb[1].clone())])) };
        for i in 0..steps + begin as usize {
            self.pass([Vec4::ZERO, Vec4::new(t + i as f32 / 240.0, (begin && i == 0) as u32 as f32, 0.0, 0.0), Vec4::ZERO, Vec4::ZERO]);
            self.cs_srv(1, &[self.grow[0].srv.clone()]);
            self.compute("skin.cs_grow", &self.grow[1].uav, 64, 64);
            self.cs_srv(1, &[None]);
            self.grow.swap(0, 1);
            if i % 200 == 199 {
                unsafe { self.ctx.Flush() };
            }
        }
        unsafe {
            let Some(p) = self.prog.cs.get("skin.cs_skin") else { return };
            self.cs_srv(1, &[self.grow[0].srv.clone()]);
            self.ctx.CSSetShader(p, None);
            self.ctx.CSSetUnorderedAccessViews(1, 1, Some(&self.skin.uav), None);
            self.ctx.Dispatch(64, 64, 1);
            self.ctx.CSSetUnorderedAccessViews(1, 1, Some(&None), None);
            self.cs_srv(1, &[None]);
            if let Some(s) = &self.skin.srv {
                self.ctx.GenerateMips(s);
            }
        }
    }
    fn tick(&self, i: usize) {
        unsafe { self.ctx.End(&self.timers[self.n % self.timers.len()].at[i]) };
    }
    fn size(&self) -> (u32, u32) {
        let f = |v: u32| ((v as f32 * self.scale.clamp(0.25, 1.0) / 8.0).round() as u32 * 8).clamp(8, v);
        (f(self.w), f(self.h))
    }
    pub fn draw(&mut self, s: &Shot) {
        let Some(t) = self.t.take() else { return };
        self.watch();
        let c = self.ctx.clone();
        let (iw, ih) = self.size();
        let phase = self.n % 32 + 1;
        let jit = [halton(phase, 2) - 0.5, halton(phase, 3) - 0.5];
        let fit = |p: &Place| {
            let mut f = p.frame;
            f.res = [self.w as f32, self.h as f32];
            f.ires = [iw as f32, ih as f32];
            f.jitter = jit;
            f.old[0] = self.jitter[0];
            f.old[1] = self.jitter[1];
            f.number = (self.n & 0xFFFF) as f32;
            f
        };
        self.fill(&self.cb[0], raw(&fit(&s.main)));
        if let Some(o) = &s.other {
            self.fill(&self.cb[3], raw(&fit(o)));
        }
        self.fill(&self.cb[2], raw(&s.step));
        let cut = s.cut || self.fresh;
        let z = Vec4::ZERO;
        let name = |p: &str| format!("{}.{p}", s.main.name);
        unsafe {
            c.Begin(&self.timers[self.n % self.timers.len()].dj);
            self.tick(0);
            let cbs = [Some(self.cb[0].clone()), Some(self.cb[1].clone()), Some(self.cb[2].clone())];
            c.CSSetConstantBuffers(0, Some(&cbs));
            c.PSSetConstantBuffers(0, Some(&cbs));
            c.VSSetConstantBuffers(0, Some(&cbs));
            c.CSSetSamplers(0, Some(&self.smp));
            c.PSSetSamplers(0, Some(&self.smp));
            c.VSSetSamplers(0, Some(&self.smp));
            c.RSSetState(&self.st.raster);
            c.OMSetDepthStencilState(&self.st.depth, 0);
            c.IASetInputLayout(None);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            // ---- whatever wears a pattern: it grows at its own speed, not at that of the pictures
            self.grow_owed = (self.grow_owed + s.main.frame.dt * 150.0).min(6.0);
            let owed = self.grow_owed as usize;
            if owed > 0 {
                self.grow_owed -= owed as f32;
                self.live(s.main.frame.dt, owed, false);
            }
            // ---- whoever looks, one step on
            self.pass([z; 4]);
            let known = [self.field[0].srv.clone(), self.noise.clone(), self.skin.srv.clone(), self.album.1.clone(), self.line.srv.clone()];
            self.cs_srv(5, &known);
            self.compute(&name("cs_player"), &self.me.2, 1, 1);
            let slot = self.n % self.news.len();
            c.CopyResource(&self.news[slot].0, &self.me.0);
            self.news[slot].1 = true;
            self.cs_srv(0, std::slice::from_ref(&self.me.1));
            if s.main.field {
                self.compute(&name("cs_field"), &self.field[1].uav, FIELD / 8, FIELD / 8);
                self.field.swap(0, 1);
            }
            self.tick(1);
            // ---- what is certainly empty
            c.VSSetShader(self.prog.vs.get("screen.vs_screen"), None);
            self.srv(0, &[self.me.1.clone(), None, None, None, None]);
            self.srv(5, &[self.field[0].srv.clone(), self.noise.clone(), self.skin.srv.clone(), self.album.1.clone(), self.line.srv.clone()]);
            self.full(&name("ps_cone"), std::slice::from_ref(&t.cone.rtv), &self.st.solid, iw.div_ceil(8), ih.div_ceil(8));
            self.tick(2);
            // ---- the place
            let to = [t.col.rtv.clone(), t.mov.rtv.clone(), t.far.rtv.clone()];
            self.pass([Vec4::new(0.0, s.other.is_some() as u32 as f32, 0.0, 0.0), z, z, z]);
            if s.other.is_some() {
                c.ClearUnorderedAccessViewFloat(t.ray[0].uav.as_ref().unwrap(), &[0.0; 4]);
                let rays = [t.ray[0].uav.clone(), t.ray[1].uav.clone(), t.ray[2].uav.clone()];
                c.OMSetRenderTargetsAndUnorderedAccessViews(Some(&to), None, 3, 3, Some(rays.as_ptr()), None);
                c.OMSetBlendState(&self.st.solid, None, u32::MAX);
                self.view(iw as f32, ih as f32);
                self.srv(4, std::slice::from_ref(&t.cone.srv));
                c.PSSetShader(self.prog.ps.get(&name("ps_world")), None);
                c.Draw(3, 0);
                c.OMSetRenderTargets(None, None);
            } else {
                c.OMSetRenderTargets(None, None);
                self.srv(4, std::slice::from_ref(&t.cone.srv));
                self.full(&name("ps_world"), &to, &self.st.solid, iw, ih);
            }
            self.tick(3);
            // ---- what one sees of another one from here
            if let Some(o) = &s.other {
                c.PSSetConstantBuffers(0, Some(&[Some(self.cb[3].clone())]));
                self.pass([Vec4::new(1.0, 0.0, 0.0, 0.0), z, z, z]);
                self.srv(1, &[t.ray[0].srv.clone(), t.ray[1].srv.clone(), t.ray[2].srv.clone()]);
                // (there, too, eight by eight rays go the first bit together)
                self.srv(4, &[None]);
                self.full(&format!("{}.ps_cone", o.name), std::slice::from_ref(&t.cone.rtv), &self.st.solid, iw.div_ceil(8), ih.div_ceil(8));
                c.OMSetRenderTargets(None, None);
                self.srv(4, std::slice::from_ref(&t.cone.srv));
                self.full(&format!("{}.ps_world", o.name), &to, &self.st.first, iw, ih);
                c.PSSetConstantBuffers(0, Some(&[Some(self.cb[0].clone())]));
                self.srv(1, &[None, None, None]);
            }
            self.tick(4);
            // ---- calm
            c.OMSetRenderTargets(None, None);
            let (a, b) = (self.n & 1, 1 - (self.n & 1));
            self.pass([z, Vec4::new(cut as u32 as f32, 0.0, 0.0, 0.0), z, z]);
            self.srv(1, &[t.col.srv.clone(), t.mov.srv.clone(), t.far.srv.clone(), t.old[b].srv.clone()]);
            self.full("taa.ps_taa", &[t.old[a].rtv.clone()], &self.st.solid, self.w, self.h);
            self.srv(1, &[None, None, None, None]);
            self.tick(5);
            // ---- what the eye does to it: it melts, it remembers
            let e = &s.eye;
            let small = &t.shine[2];
            let m = &t.melt[a];
            self.pass([z, Vec4::new(e.melt[0], if cut { 0.0 } else { e.melt[1] }, e.melt[2], 0.0), Vec4::new(small.w as f32, small.h as f32, 0.0, 0.0), z]);
            self.srv(1, &[t.melt[b].srv.clone(), small.srv.clone()]);
            self.full("screen.ps_drift", std::slice::from_ref(&m.rtv), &self.st.solid, m.w, m.h);
            let u = &t.used[a];
            self.pass([z, Vec4::new(1.0 - (-s.main.frame.dt / 1.4).exp(), 0.0, 0.0, 0.0), z, z]);
            self.srv(1, &[t.used[b].srv.clone(), small.srv.clone()]);
            self.full("screen.ps_used", std::slice::from_ref(&u.rtv), &self.st.solid, u.w, u.h);
            self.srv(1, &[None, None, None]);
            self.pass([z, Vec4::new(e.after, 0.0, 0.0, 0.0), z, z]);
            c.OMSetRenderTargets(None, None);
            self.srv(1, &[t.old[a].srv.clone(), m.srv.clone(), u.srv.clone()]);
            self.full("screen.ps_trip", std::slice::from_ref(&t.scene.rtv), &self.st.solid, self.w, self.h);
            // ---- lights: sparks and bands
            self.lights(s, &t, a);
            // ---- shine
            c.VSSetShader(self.prog.vs.get("screen.vs_screen"), None);
            let mut from = &t.scene;
            for (i, d) in t.shine.iter().enumerate() {
                self.pass([z, z, Vec4::new(1.0 / from.w as f32, 1.0 / from.h as f32, 0.0, 0.0), z]);
                c.OMSetRenderTargets(None, None);
                self.srv(1, std::slice::from_ref(&from.srv));
                self.full(if i == 0 { "screen.ps_first" } else { "screen.ps_down" }, std::slice::from_ref(&d.rtv), &self.st.solid, d.w, d.h);
                from = d;
            }
            for i in (0..t.shine.len() - 1).rev() {
                let (from, to) = (&t.shine[i + 1], &t.shine[i]);
                // (each size weighs about the same: a wide, soft shine instead of a small hard one)
                self.pass([z, Vec4::new(0.92, 0.0, 0.0, 0.0), Vec4::new(1.0 / from.w as f32, 1.0 / from.h as f32, 0.0, 0.0), z]);
                c.OMSetRenderTargets(None, None);
                self.srv(1, std::slice::from_ref(&from.srv));
                self.full("screen.ps_up", std::slice::from_ref(&to.rtv), &self.st.add, to.w, to.h);
            }
            self.tick(6);
            // ---- the screen
            // (what was added up seven times weighs seven times as much)
            self.pass([z, Vec4::new(e.shine, e.exposure, e.sharp, e.lids), e.veil, Vec4::new(e.near, 0.0, 0.0, 0.0)]);
            c.OMSetRenderTargets(None, None);
            self.srv(1, &[t.scene.srv.clone(), t.shine[0].srv.clone(), t.shine[2].srv.clone()]);
            self.full("screen.ps_final", std::slice::from_ref(&self.back.rtv), &self.st.solid, self.w, self.h);
            let n = self.fill_many(&self.marks, s.marks);
            if n > 0 {
                c.VSSetShader(self.prog.vs.get("marks.vs_marks"), None);
                c.VSSetShaderResources(1, Some(std::slice::from_ref(&self.marks.srv)));
                self.srv(1, &[self.marks.srv.clone(), self.strokes.srv.clone()]);
                c.PSSetShader(self.prog.ps.get("marks.ps_marks"), None);
                c.OMSetBlendState(&self.st.over, None, u32::MAX);
                c.DrawInstanced(6, n, 0, 0);
            }
            self.tick(7);
            c.End(&self.timers[self.n % self.timers.len()].dj);
            c.OMSetRenderTargets(None, None);
            // (what is read by this picture is written by the next one)
            let none = [const { None }; 10];
            self.srv(0, &none);
            self.cs_srv(0, &none);
        }
        let l = self.timers.len();
        self.timers[self.n % l].busy = true;
        self.jitter = jit;
        self.n += 1;
        self.fresh = false;
        self.t = Some(t);
    }
    fn lights(&self, s: &Shot, t: &Targets, now: usize) {
        let c = &self.ctx;
        let n = self.fill_many(&self.motes, s.motes);
        if let Some(l) = s.line {
            self.fill_many(&self.line, l);
        }
        if n == 0 && s.bands.is_empty() {
            return;
        }
        unsafe {
            c.OMSetRenderTargets(Some(std::slice::from_ref(&t.scene.rtv)), None);
            c.OMSetBlendState(&self.st.add, None, u32::MAX);
            self.view(self.w as f32, self.h as f32);
            self.srv(0, &[self.me.1.clone(), self.motes.srv.clone(), t.old[now].srv.clone(), self.line.srv.clone(), t.melt[now].srv.clone()]);
            c.VSSetShaderResources(0, Some(&[self.me.1.clone(), self.motes.srv.clone(), None, self.line.srv.clone()]));
            if n > 0 {
                c.VSSetShader(self.prog.vs.get("light.vs_mote"), None);
                c.PSSetShader(self.prog.ps.get("light.ps_mote"), None);
                self.pass([Vec4::ZERO; 4]);
                c.DrawInstanced(6, n, 0, 0);
            }
            c.VSSetShader(self.prog.vs.get("light.vs_band"), None);
            c.PSSetShader(self.prog.ps.get("light.ps_band"), None);
            for b in s.bands.iter().filter(|b| b.n > 1) {
                let fine = b.fine.max(1);
                let (a, l) = (Vec4::new(b.first as f32, b.n as f32, fine as f32, b.round as f32), Vec4::new(b.width, b.bright, b.hue, b.turn));
                let (lo, hi) = if b.all.0 < b.all.1 { b.all } else { (b.first, b.first + b.n - 1) };
                let all = Vec4::new(0.0, b.over, lo as f32, hi as f32);
                self.pass([a, l, all, Vec4::ZERO]);
                c.Draw((b.n - 1) * 6 * fine, 0);
                if b.round > 0 {
                    self.pass([a, l, all + Vec4::X, Vec4::ZERO]);
                    c.Draw((b.n - 1) * fine / b.round * 6, 0);
                }
            }
            self.srv(0, &[None, None, None, None, None]);
            c.VSSetShaderResources(0, Some(&[None, None, None, None]));
        }
    }
    /// Keeps what is on the screen right now as a photograph.
    pub fn remember(&mut self, slot: u32) {
        let Some(t) = &self.t else { return };
        let Some(to) = self.album.2.get(slot as usize) else { return };
        self.pass([Vec4::ZERO; 4]);
        unsafe {
            self.ctx.CSSetConstantBuffers(0, Some(&[Some(self.cb[0].clone()), Some(self.cb[1].clone())]));
            self.ctx.CSSetSamplers(0, Some(&self.smp));
        }
        self.cs_srv(1, &[t.shine[0].srv.clone(), t.scene.srv.clone()]);
        self.compute("album.cs_keep", to, ALBUM.0.div_ceil(8), ALBUM.1.div_ceil(8));
        self.cs_srv(1, &[None, None]);
    }
    /// How long the chip has worked for a picture, if that is known anew. The last step paints on what the screen has given back,
    /// and sometimes has to wait for it: that is no work, and a coarser picture would not make it any shorter. (By itself it takes less
    /// than half as long as the step before it, however large the picture is.)
    pub fn work(&self) -> Option<f32> {
        let s = &self.gpu_step;
        self.gpu_new.then(|| self.gpu_ms - (s[6] - 0.5 * s[5] - 0.05).max(0.0))
    }
    /// What the timers say about a picture that is finished by now.
    fn watch(&mut self) {
        self.gpu_new = false;
        let i = self.n % self.timers.len();
        if !self.timers[i].busy {
            return;
        }
        self.timers[i].busy = false;
        unsafe {
            let mut d = D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default();
            if self.ctx.GetData(&self.timers[i].dj, Some(&mut d as *mut _ as *mut c_void), size_of_val(&d) as u32, D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32).is_err() || d.Disjoint.as_bool() || d.Frequency == 0 {
                return;
            }
            let mut v = [0u64; STEPS.len() + 1];
            for (q, v) in self.timers[i].at.iter().zip(&mut v) {
                if self.ctx.GetData(q, Some(v as *mut _ as *mut c_void), 8, D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32).is_err() {
                    return;
                }
            }
            if v[0] == 0 || v[STEPS.len()] < v[0] {
                return;
            }
            let ms = |a: u64, b: u64| b.saturating_sub(a) as f32 / d.Frequency as f32 * 1000.0;
            for k in 0..STEPS.len() {
                self.gpu_step[k] = ms(v[k], v[k + 1]);
            }
            self.gpu_ms = ms(v[0], v[STEPS.len()]);
            self.gpu_new = true;
        }
    }
    /// The newest record of whoever looks that has come back, a few pictures old.
    pub fn me(&mut self) -> Option<Me> {
        let l = self.news.len();
        for back in 1..=l {
            let i = (self.n + l - back) % l;
            if !self.news[i].1 {
                return None;
            }
            unsafe {
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                if self.ctx.Map(&self.news[i].0, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut m)).is_ok() {
                    let v = *(m.pData as *const Me);
                    self.ctx.Unmap(&self.news[i].0, 0);
                    // everything older is of no interest any more
                    for b in back..=l {
                        self.news[(self.n + l - b) % l].1 = false;
                    }
                    return Some(v);
                }
            }
        }
        None
    }
    /// Blocks until the screen is ready for another picture.
    pub fn wait(&self, ms: u32) {
        if let Some(s) = &self.swap {
            unsafe { WaitForSingleObjectEx(s.wait, ms, false) };
        }
    }
    /// So many pictures may be on their way to the screen.
    pub fn queue(&mut self, n: u32) {
        if let Some(s) = self.swap.as_mut().filter(|s| s.queue != n) {
            s.queue = n;
            let _ = unsafe { s.sc.SetMaximumFrameLatency(n) };
        }
    }
    /// The chip shall not wait with this picture until it is handed over.
    pub fn begin_now(&self) {
        unsafe { self.ctx.Flush() };
    }
    /// Shows the picture. False when the graphics driver went away.
    pub fn present(&self, sync: bool) -> bool {
        let Some(s) = &self.swap else {
            unsafe { self.ctx.Flush() };
            return true;
        };
        let r = unsafe { s.sc.Present(sync as u32, if !sync && s.tear { DXGI_PRESENT_ALLOW_TEARING } else { DXGI_PRESENT(0) }) };
        r != DXGI_ERROR_DEVICE_REMOVED && r != DXGI_ERROR_DEVICE_RESET
    }
    /// For tests: how many pictures have been on the screen by now, and at which of its turns the last one got there.
    #[cfg(feature = "lab")]
    pub fn shown(&self) -> Option<(u32, u32)> {
        let mut s = DXGI_FRAME_STATISTICS::default();
        unsafe { self.swap.as_ref()?.sc.GetFrameStatistics(&mut s).ok()? };
        Some((s.PresentCount, s.PresentRefreshCount))
    }
    /// Why the driver went away.
    pub fn excuse(&self) -> String {
        unsafe { self.dev.GetDeviceRemovedReason() }.err().map_or("none".into(), |e| format!("{e}"))
    }
    /// The last picture as pixels, at once.
    pub fn grab(&self) -> Vec<u8> {
        self.read(self.back.tex.as_ref(), 0, self.w, self.h).unwrap_or_default()
    }
    /// Asks for the last picture. Whoever plays must not notice: `shot` has it a few pictures later.
    pub fn shoot(&mut self) {
        if let (None, Some(t)) = (&self.big, self.back.tex.as_ref())
            && let Ok(at) = self.shelf(t)
        {
            unsafe { self.ctx.CopyResource(&at, t) };
            self.big = Some(Big { at, since: self.n, w: self.w, h: self.h, got: Vec::with_capacity((self.w * self.h * 4) as usize) });
        }
    }
    pub fn shot(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        let b = self.big.as_mut().filter(|b| self.n >= b.since + 5)?;
        let (row, rows) = (b.w as usize * 4, b.h as usize);
        unsafe {
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&b.at, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut m)).ok()?;
            // (a sixteenth of it with every picture)
            let from = b.got.len() / row;
            for y in from..(from + rows.div_ceil(16)).min(rows) {
                b.got.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), row));
            }
            self.ctx.Unmap(&b.at, 0);
        }
        if b.got.len() < row * rows {
            return None;
        }
        self.big.take().map(|b| (b.w, b.h, b.got))
    }
    /// The living pattern as pixels.
    #[cfg(feature = "lab")]
    pub fn peek(&self) -> Vec<u8> {
        let half = |b: &[u8]| {
            let v = u16::from_le_bytes([b[0], b[1]]) as u32;
            let (s, e, m) = (v >> 15, (v >> 10) & 31, v & 1023);
            let f = if e == 0 { m as f32 / 16777216.0 } else { f32::from_bits(((e + 112) << 23) | (m << 13)) };
            if s == 1 { -f } else { f }
        };
        let raw = self.read_wide(self.skin.tex.as_ref(), 0, 512, 512, 8).unwrap_or_default();
        raw.chunks(8).flat_map(|p| {
            let g = |i: usize| ((if i == 1 || i == 2 { half(&p[i * 2..]) * 2.0 + 0.5 } else { half(&p[i * 2..]) }).clamp(0.0, 1.0) * 255.0) as u8;
            [g(0), g(1), g(2), 255]
        }).collect()
    }
    /// One photograph as pixels.
    pub fn photo(&self, slot: u32) -> Option<Vec<u8>> {
        self.read(self.album.0.as_ref(), slot, ALBUM.0, ALBUM.1)
    }
    /// Asks for a photograph. It takes a few pictures until `fetched` has it: whoever waited for it would drop one.
    pub fn fetch(&mut self, slot: u32) {
        self.to_post.push(slot);
    }
    pub fn fetched(&mut self) -> Option<(u32, Vec<u8>)> {
        let to = self.post.clone()?;
        let Some((slot, since)) = self.posted else {
            let slot = if self.to_post.is_empty() { return None } else { self.to_post.remove(0) };
            unsafe { self.ctx.CopySubresourceRegion(&to, 0, 0, 0, 0, self.album.0.as_ref()?, slot, None) };
            self.posted = Some((slot, self.n));
            return None;
        };
        if self.n < since + 5 {
            return None;
        }
        unsafe {
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&to, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut m)).ok()?;
            let (w, h) = (ALBUM.0 as usize * 4, ALBUM.1 as usize);
            let mut o = Vec::with_capacity(w * h);
            for y in 0..h {
                o.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w));
            }
            self.ctx.Unmap(&to, 0);
            self.posted = None;
            Some((slot, o))
        }
    }
    pub fn set_photo(&self, slot: u32, d: &[u8]) {
        if let Some(t) = &self.album.0
            && d.len() == (ALBUM.0 * ALBUM.1 * 4) as usize
            && slot < ALBUM.2
        {
            unsafe { self.ctx.UpdateSubresource(t, slot, None, d.as_ptr() as _, ALBUM.0 * 4, 0) };
        }
    }
    fn read(&self, t: Option<&ID3D11Texture2D>, slice: u32, w: u32, h: u32) -> Option<Vec<u8>> {
        self.read_wide(t, slice, w, h, 4)
    }
    /// A place from which the processor can read something like this.
    fn shelf(&self, t: &ID3D11Texture2D) -> Result<ID3D11Texture2D> {
        unsafe {
            let mut d = D3D11_TEXTURE2D_DESC::default();
            t.GetDesc(&mut d);
            (d.Usage, d.BindFlags, d.MiscFlags, d.CPUAccessFlags, d.ArraySize, d.MipLevels) = (D3D11_USAGE_STAGING, 0, 0, D3D11_CPU_ACCESS_READ.0 as u32, 1, 1);
            make(|p| self.dev.CreateTexture2D(&d, None, Some(p)))
        }
    }
    fn read_wide(&self, t: Option<&ID3D11Texture2D>, slice: u32, w: u32, h: u32, one: usize) -> Option<Vec<u8>> {
        unsafe {
            let t = t?;
            let mut d = D3D11_TEXTURE2D_DESC::default();
            t.GetDesc(&mut d);
            let s = self.shelf(t).ok()?;
            self.ctx.CopySubresourceRegion(&s, 0, 0, 0, 0, t, slice * d.MipLevels, None);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&s, 0, D3D11_MAP_READ, 0, Some(&mut m)).ok()?;
            let mut o = Vec::with_capacity((w * h) as usize * one);
            for y in 0..h {
                o.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add((y * m.RowPitch) as usize), w as usize * one));
            }
            self.ctx.Unmap(&s, 0);
            Some(o)
        }
    }
    /// Without a screen nothing holds the pictures back: waits until the one before the last two is done.
    #[cfg(feature = "lab")]
    pub fn pace(&self) {
        let l = self.timers.len();
        let i = (self.n + l - 3) % l;
        if !self.timers[i].busy {
            return;
        }
        let mut d = D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default();
        while d.Frequency == 0 {
            if unsafe { self.ctx.GetData(&self.timers[i].dj, Some(&mut d as *mut _ as *mut c_void), size_of_val(&d) as u32, 0) }.is_err() {
                return;
            }
            std::hint::spin_loop();
        }
    }
    /// Waits until the chip has nothing left to do.
    pub fn finish(&self) {
        unsafe {
            if let Ok(q) = make::<ID3D11Query>(|p| self.dev.CreateQuery(&D3D11_QUERY_DESC { Query: D3D11_QUERY_EVENT, MiscFlags: 0 }, Some(p))) {
                self.ctx.End(&q);
                let mut v = windows::core::BOOL(0);
                for _ in 0..2_000_000 {
                    let _ = self.ctx.GetData(&q, Some(&mut v as *mut _ as _), 4, 0);
                    if v.as_bool() {
                        break;
                    }
                    std::thread::yield_now();
                }
            }
        }
    }
}
