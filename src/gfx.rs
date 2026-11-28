//! 3D rendering helpers: lit shader, additive/soft materials, mesh builders and procedural textures.
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

pub const MAXC: i32 = 52;
pub const MAXR: i32 = 40;

pub fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

pub fn rot2(v: Vec2, a: f32) -> Vec2 {
    vec2(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos())
}

pub const GLYPHS: [&[(f32, f32, f32, f32)]; 8] = [
    &[(0.0, -1.0, 0.0, 1.0), (0.0, -0.2, 0.7, -0.8)],
    &[(-0.6, -1.0, 0.6, 1.0), (0.6, -1.0, -0.6, 1.0)],
    &[(0.0, -1.0, 0.0, 1.0), (-0.6, -0.5, 0.6, -0.5), (-0.6, 0.3, 0.6, 0.3)],
    &[(-0.6, -1.0, 0.0, 0.0), (0.0, 0.0, -0.6, 1.0), (0.0, -1.0, 0.0, 1.0)],
    &[(-0.6, 1.0, 0.0, -1.0), (0.0, -1.0, 0.6, 1.0), (-0.35, 0.2, 0.35, 0.2)],
    &[(-0.6, -1.0, 0.6, -1.0), (0.0, -1.0, 0.0, 1.0), (-0.6, 1.0, 0.6, 1.0)],
    &[(0.0, -1.0, 0.6, 0.0), (0.6, 0.0, 0.0, 1.0), (0.0, 1.0, -0.6, 0.0), (-0.6, 0.0, 0.0, -1.0)],
    &[(-0.6, -1.0, -0.6, 1.0), (-0.6, -1.0, 0.6, 0.0), (0.6, 0.0, -0.6, 1.0)],
];

// ---------- software raster buffer ----------
pub struct Buf {
    pub w: usize,
    pub h: usize,
    pub d: Vec<u8>,
}
impl Buf {
    pub fn new(w: usize, h: usize, fill: [u8; 4]) -> Self {
        let mut d = Vec::with_capacity(w * h * 4);
        for _ in 0..w * h {
            d.extend_from_slice(&fill);
        }
        Buf { w, h, d }
    }
    /// anti-aliased segment. `alpha_mode`: write white + max alpha; otherwise blend colour into rgb.
    pub fn seg(&mut self, a: Vec2, b: Vec2, wd: f32, c: [u8; 3], alpha_mode: bool) {
        let pad = wd + 1.5;
        let x0 = (a.x.min(b.x) - pad).floor().max(0.0) as usize;
        let x1 = ((a.x.max(b.x) + pad).ceil() as usize).min(self.w.saturating_sub(1));
        let y0 = (a.y.min(b.y) - pad).floor().max(0.0) as usize;
        let y1 = ((a.y.max(b.y) + pad).ceil() as usize).min(self.h.saturating_sub(1));
        let ab = b - a;
        let l2 = ab.length_squared().max(1e-6);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
                let d = (p - (a + ab * t)).length();
                let cov = (wd + 0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let i = (y * self.w + x) * 4;
                    if alpha_mode {
                        self.d[i] = 255;
                        self.d[i + 1] = 255;
                        self.d[i + 2] = 255;
                        let na = (cov * 255.0) as u8;
                        if na > self.d[i + 3] {
                            self.d[i + 3] = na;
                        }
                    } else {
                        for k in 0..3 {
                            let o = self.d[i + k] as f32;
                            self.d[i + k] = (o + (c[k] as f32 - o) * cov) as u8;
                        }
                    }
                }
            }
        }
    }
    pub fn tex(&self) -> Texture2D {
        let t = Texture2D::from_rgba8(self.w as u16, self.h as u16, &self.d);
        t.set_filter(FilterMode::Linear);
        t
    }
}

fn glyph_segs(buf: &mut Buf, c: Vec2, ang: f32, scale: f32, id: usize, wd: f32, col: [u8; 3], alpha_mode: bool) {
    for &(x1, y1, x2, y2) in GLYPHS[id % 8] {
        let a = c + rot2(vec2(x1, y1) * scale, ang);
        let b = c + rot2(vec2(x2, y2) * scale, ang);
        buf.seg(a, b, wd, col, alpha_mode);
    }
}

pub fn make_glow() -> Texture2D {
    let sz = 128usize;
    let mut b = Buf::new(sz, sz, [255, 255, 255, 0]);
    for y in 0..sz {
        for x in 0..sz {
            let dx = (x as f32 + 0.5) / sz as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / sz as f32 * 2.0 - 1.0;
            let d = (dx * dx + dy * dy).sqrt();
            let a = (1.0 - d).max(0.0);
            b.d[(y * sz + x) * 4 + 3] = (a * a * a * 255.0) as u8;
        }
    }
    b.tex()
}

pub fn make_star() -> Texture2D {
    let sz = 64usize;
    let mut b = Buf::new(sz, sz, [255, 255, 255, 0]);
    for y in 0..sz {
        for x in 0..sz {
            let dx = ((x as f32 + 0.5) / sz as f32 * 2.0 - 1.0).abs();
            let dy = ((y as f32 + 0.5) / sz as f32 * 2.0 - 1.0).abs();
            let v = dx.sqrt() + dy.sqrt();
            let star = (1.15 - v).clamp(0.0, 1.0);
            let r = (dx * dx + dy * dy).sqrt();
            let core = (1.0 - r * 2.2).max(0.0).powi(2);
            let a = (star.powf(1.3) + core).min(1.0);
            b.d[(y * sz + x) * 4 + 3] = (a * 255.0) as u8;
        }
    }
    b.tex()
}

pub fn make_heart() -> Texture2D {
    let sz = 64usize;
    let mut b = Buf::new(sz, sz, [255, 255, 255, 0]);
    for y in 0..sz {
        for x in 0..sz {
            let px = ((x as f32 + 0.5) / sz as f32 * 2.0 - 1.0) * 1.25;
            let py = -((y as f32 + 0.5) / sz as f32 * 2.0 - 1.0) * 1.25 + 0.15;
            let f = (px * px + py * py - 1.0).powi(3) - px * px * py.powi(3);
            let a = (-f * 25.0).clamp(0.0, 1.0);
            b.d[(y * sz + x) * 4 + 3] = (a * 255.0) as u8;
        }
    }
    b.tex()
}

pub fn make_paw() -> Texture2D {
    let sz = 64usize;
    let mut b = Buf::new(sz, sz, [255, 255, 255, 0]);
    let mut blob = |cx: f32, cy: f32, r: f32| {
        for y in 0..sz {
            for x in 0..sz {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let a = ((r + 0.7 - d)).clamp(0.0, 1.0);
                let i = (y * sz + x) * 4 + 3;
                let na = (a * 255.0) as u8;
                if na > b.d[i] {
                    b.d[i] = na;
                }
            }
        }
    };
    blob(32.0, 40.0, 13.0);
    for k in 0..4 {
        let a = -PI / 2.0 + (k as f32 - 1.5) * 0.62;
        blob(32.0 + a.cos() * 25.0, 36.0 + a.sin() * 25.0, 6.5);
    }
    b.tex()
}

pub fn make_ring() -> Texture2D {
    let sz = 256usize;
    let mut b = Buf::new(sz, sz, [255, 255, 255, 0]);
    for y in 0..sz {
        for x in 0..sz {
            let dx = x as f32 + 0.5 - 128.0;
            let dy = y as f32 + 0.5 - 128.0;
            let r = (dx * dx + dy * dy).sqrt();
            let a = (3.5 - (r - 118.0).abs()).clamp(0.0, 1.0).max(0.4 * (1.5 - (r - 108.0).abs()).clamp(0.0, 1.0));
            b.d[(y * sz + x) * 4 + 3] = (a * 255.0) as u8;
        }
    }
    b.tex()
}

/// The spell-circle texture: rings, rune band, hexagram. White with alpha.
pub fn make_rune() -> Texture2D {
    let sz = 512usize;
    let c = sz as f32 / 2.0;
    let mut b = Buf::new(sz, sz, [255, 255, 255, 0]);
    let rings = [(0.985, 2.4), (0.90, 1.4), (0.50, 1.8), (0.30, 1.2)];
    for y in 0..sz {
        for x in 0..sz {
            let dx = x as f32 + 0.5 - c;
            let dy = y as f32 + 0.5 - c;
            let r = (dx * dx + dy * dy).sqrt();
            let mut a = 0.0f32;
            for (rr, w) in rings {
                a = a.max((w + 0.6 - (r - rr * c).abs()).clamp(0.0, 1.0));
            }
            b.d[(y * sz + x) * 4 + 3] = (a * 255.0) as u8;
        }
    }
    let n = 16;
    for k in 0..n {
        let a = k as f32 * TAU / n as f32;
        let p = vec2(c, c) + vec2(a.cos(), a.sin()) * c * 0.94;
        glyph_segs(&mut b, p, a + PI / 2.0, c * 0.035, k % 8, 1.6, [255; 3], true);
    }
    for tri_i in 0..2 {
        let base = if tri_i == 0 { 0.0 } else { PI / 3.0 };
        for k in 0..3 {
            let a0 = base + k as f32 * TAU / 3.0 - PI / 2.0;
            let a1 = base + (k + 1) as f32 * TAU / 3.0 - PI / 2.0;
            let p0 = vec2(c, c) + vec2(a0.cos(), a0.sin()) * c * 0.88;
            let p1 = vec2(c, c) + vec2(a1.cos(), a1.sin()) * c * 0.88;
            b.seg(p0, p1, 1.5, [255; 3], true);
        }
    }
    for k in 0..24 {
        let a = k as f32 * TAU / 24.0;
        let d = vec2(a.cos(), a.sin());
        b.seg(vec2(c, c) + d * c * 0.5, vec2(c, c) + d * c * 0.58, 1.0, [255; 3], true);
    }
    b.tex()
}

/// Neutral grey stone floor (tinted per level with the vertex colour). Rune tiles are baked in.
pub fn make_floor(cols: i32, rows: i32) -> Texture2D {
    let ts = 32usize;
    let w = cols as usize * ts;
    let h = rows as usize * ts;
    let mut b = Buf::new(w, h, [0, 0, 0, 255]);
    for y in 0..h {
        for x in 0..w {
            let tx = (x / ts) as i32;
            let ty = (y / ts) as i32;
            let u = (x % ts) as f32 / ts as f32;
            let v = (y % ts) as f32 / ts as f32;
            let hs = hash(tx, ty);
            let nz = hash(x as i32 * 3 + 7, y as i32 * 5 + 1);
            let mut l = 0.52 + 0.22 * hs + 0.07 * (nz - 0.5) + 0.04 * ((x as f32 * 0.05 + y as f32 * 0.03 + hs * 20.0).sin());
            let eu = u.min(1.0 - u);
            let ev = v.min(1.0 - v);
            let e = eu.min(ev);
            if e < 0.03 {
                l *= 0.22;
            } else if e < 0.07 {
                let lit = if eu < ev { u < 0.5 } else { v < 0.5 };
                l += if lit { 0.13 } else { -0.14 };
            }
            let g = (l.clamp(0.0, 1.0) * 255.0) as u8;
            let i = (y * w + x) * 4;
            b.d[i] = g;
            b.d[i + 1] = g;
            b.d[i + 2] = g;
        }
    }
    for ty in 0..rows {
        for tx in 0..cols {
            let hs = hash(tx, ty);
            let o = vec2(tx as f32 * ts as f32, ty as f32 * ts as f32);
            if hs > 0.8 && hs <= 0.91 {
                let p0 = o + vec2(ts as f32 * 0.2, ts as f32 * 0.3);
                let p1 = o + vec2(ts as f32 * 0.55, ts as f32 * 0.6);
                let p2 = o + vec2(ts as f32 * 0.82, ts as f32 * 0.55);
                b.seg(p0, p1, 0.8, [30, 30, 30], false);
                b.seg(p1, p2, 0.8, [30, 30, 30], false);
            }
            let hg = hash(tx * 7 + 3, ty * 13 + 1);
            if hg > 0.91 {
                let id = ((hg * 1000.0) as usize) % 8;
                glyph_segs(&mut b, o + vec2(ts as f32 / 2.0, ts as f32 / 2.0), 0.0, ts as f32 * 0.28, id, 1.4, [255, 255, 255], false);
            }
        }
    }
    b.tex()
}

// ---------- shaders ----------
const VERT_BASIC: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}";
const FRAG_BASIC: &str = "#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}";
const VERT_LIT: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying vec2 uv;
varying vec4 color;
varying vec3 wpos;
varying vec3 wnor;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    vec4 wp = Model * vec4(position, 1.0);
    wpos = wp.xyz;
    wnor = (Model * vec4(normal.xyz, 0.0)).xyz;
    gl_Position = Projection * wp;
    color = color0 / 255.0;
    uv = texcoord;
}";
const FRAG_LIT: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
varying vec4 color;
varying vec3 wpos;
varying vec3 wnor;
uniform sampler2D Texture;
uniform vec3 CamPos;
uniform vec3 MoonDir;
uniform vec3 PointPos;
uniform vec3 PointCol;
uniform vec3 MagicCol;
uniform vec3 FogCol;
void main() {
    vec4 base = color * texture2D(Texture, uv);
    vec3 n = normalize(wnor);
    vec3 V = normalize(CamPos - wpos);
    if (dot(n, V) < 0.0) n = -n;
    vec3 L = normalize(MoonDir);
    float d = max(dot(n, L), 0.0);
    vec3 pl = PointPos - wpos;
    float dist = length(pl);
    float pd = max(dot(n, pl / dist), 0.0) / (1.0 + 0.10 * dist * dist);
    float rim = pow(1.0 - max(dot(n, V), 0.0), 3.0);
    vec3 H = normalize(L + V);
    float spec = pow(max(dot(n, H), 0.0), 40.0);
    vec3 lit = base.rgb * (vec3(0.46, 0.42, 0.56) + d * vec3(0.62, 0.60, 0.80) + pd * PointCol * 1.7)
             + MagicCol * rim * 0.55 + vec3(spec) * 0.4;
    float fd = length(CamPos - wpos);
    float fg = clamp((fd - 26.0) / 60.0, 0.0, 0.8);
    lit = mix(lit, FogCol, fg);
    gl_FragColor = vec4(lit, base.a);
}";

pub struct Light {
    pub cam_pos: Vec3,
    pub point_pos: Vec3,
    pub point_col: Vec3,
    pub magic_col: Vec3,
    pub fog_col: Vec3,
}

#[derive(Clone, Copy)]
pub struct Cam {
    pub pos: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fovy: f32,
}
impl Cam {
    pub fn fwd(&self) -> Vec3 {
        (self.target - self.pos).normalize()
    }
    pub fn right(&self) -> Vec3 {
        self.fwd().cross(self.up).normalize()
    }
    pub fn up2(&self) -> Vec3 {
        self.right().cross(self.fwd()).normalize()
    }
    pub fn apply(&self) {
        set_camera(&Camera3D {
            position: self.pos,
            target: self.target,
            up: self.up,
            fovy: self.fovy,
            projection: Projection::Perspective,
            ..Default::default()
        });
    }
    pub fn project(&self, p: Vec3) -> Option<Vec2> {
        let aspect = screen_width() / screen_height();
        let m = Mat4::perspective_rh_gl(self.fovy, aspect, 0.01, 10000.0) * Mat4::look_at_rh(self.pos, self.target, self.up);
        let c = m * vec4(p.x, p.y, p.z, 1.0);
        if c.w <= 0.0 {
            return None;
        }
        let nx = c.x / c.w;
        let ny = c.y / c.w;
        Some(vec2((nx * 0.5 + 0.5) * screen_width(), (1.0 - (ny * 0.5 + 0.5)) * screen_height()))
    }
}

pub struct Gfx {
    pub lit: Material,
    pub add: Material,
    pub soft: Material,
    pub glow: Texture2D,
    pub star: Texture2D,
    pub heart: Texture2D,
    pub paw: Texture2D,
    pub ring: Texture2D,
    pub rune: Texture2D,
    pub floor: Texture2D,
    sp: (Vec<Vec3>, Vec<Vec2>, Vec<u16>),
}

fn gen_sphere(rings: usize, slices: usize) -> (Vec<Vec3>, Vec<Vec2>, Vec<u16>) {
    let mut p = vec![];
    let mut uv = vec![];
    let mut idx = vec![];
    for i in 0..=rings {
        let v = i as f32 / rings as f32;
        let phi = PI * v;
        for j in 0..=slices {
            let u = j as f32 / slices as f32;
            let th = TAU * u;
            p.push(vec3(phi.sin() * th.cos(), phi.cos(), phi.sin() * th.sin()));
            uv.push(vec2(u, v));
        }
    }
    let w = slices + 1;
    for i in 0..rings {
        for j in 0..slices {
            let a = (i * w + j) as u16;
            let b = a + 1;
            let c = ((i + 1) * w + j) as u16;
            let d = c + 1;
            idx.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    (p, uv, idx)
}

fn mat(frag: &str, vert: &str, depth_write: bool, blend: BlendState, uniforms: Vec<UniformDesc>) -> Material {
    load_material(
        ShaderSource::Glsl { vertex: vert, fragment: frag },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write,
                color_blend: Some(blend),
                ..Default::default()
            },
            uniforms,
            ..Default::default()
        },
    )
    .expect("material")
}

impl Gfx {
    pub fn new(_cols: i32, _rows: i32) -> Self {
        let alpha = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
        let addb = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::One);
        let u3 = |n: &str| UniformDesc::new(n, UniformType::Float3);
        let lit = mat(
            FRAG_LIT,
            VERT_LIT,
            true,
            alpha,
            vec![u3("CamPos"), u3("MoonDir"), u3("PointPos"), u3("PointCol"), u3("MagicCol"), u3("FogCol")],
        );
        let add = mat(FRAG_BASIC, VERT_BASIC, false, addb, vec![]);
        let soft = mat(FRAG_BASIC, VERT_BASIC, false, alpha, vec![]);
        Gfx {
            lit,
            add,
            soft,
            glow: make_glow(),
            star: make_star(),
            heart: make_heart(),
            paw: make_paw(),
            ring: make_ring(),
            rune: make_rune(),
            floor: make_floor(MAXC, MAXR),
            sp: gen_sphere(9, 16),
        }
    }

    pub fn use_lit(&self, l: &Light) {
        self.lit.set_uniform("CamPos", l.cam_pos);
        self.lit.set_uniform("MoonDir", vec3(0.35, 0.85, 0.4));
        self.lit.set_uniform("PointPos", l.point_pos);
        self.lit.set_uniform("PointCol", l.point_col);
        self.lit.set_uniform("MagicCol", l.magic_col);
        self.lit.set_uniform("FogCol", l.fog_col);
        gl_use_material(&self.lit);
    }
    pub fn use_add(&self) {
        gl_use_material(&self.add);
    }
    pub fn use_soft(&self) {
        gl_use_material(&self.soft);
    }
    pub fn use_plain(&self) {
        gl_use_default_material();
    }

    pub fn ell(&self, c: Vec3, basis: [Vec3; 3], s: Vec3, color: Color) {
        let mut vs = Vec::with_capacity(self.sp.0.len());
        let col: [u8; 4] = color.into();
        for (k, u) in self.sp.0.iter().enumerate() {
            let l = *u * s;
            let pos = c + basis[0] * l.x + basis[1] * l.y + basis[2] * l.z;
            let nl = *u / s;
            let n = (basis[0] * nl.x + basis[1] * nl.y + basis[2] * nl.z).normalize_or_zero();
            let ao = 0.62 + 0.38 * ((n.y + 0.9) / 1.25).clamp(0.0, 1.0).powf(0.8);
            let c2 = [(col[0] as f32 * ao) as u8, (col[1] as f32 * ao) as u8, (col[2] as f32 * ao) as u8, col[3]];
            vs.push(Vertex { position: pos, uv: self.sp.1[k], color: c2, normal: vec4(n.x, n.y, n.z, 0.0) });
        }
        draw_mesh(&Mesh { vertices: vs, indices: self.sp.2.clone(), texture: None });
    }
    pub fn ball(&self, c: Vec3, r: f32, color: Color) {
        self.ell(c, [Vec3::X, Vec3::Y, Vec3::Z], vec3(r, r, r), color);
    }
    /// flat-shaded triangles (double sided thanks to the shader)
    pub fn tris(&self, tris: &[[Vec3; 3]], color: Color) {
        let col: [u8; 4] = color.into();
        let mut vs = Vec::with_capacity(tris.len() * 3);
        let mut idx = Vec::with_capacity(tris.len() * 3);
        for t in tris {
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            for p in t {
                idx.push(vs.len() as u16);
                vs.push(Vertex { position: *p, uv: vec2(0.5, 0.5), color: col, normal: vec4(n.x, n.y, n.z, 0.0) });
            }
        }
        draw_mesh(&Mesh { vertices: vs, indices: idx, texture: None });
    }
    pub fn cuboid(&self, c: Vec3, s: Vec3, color: Color) {
        let h = s * 0.5;
        let mut t = vec![];
        let p = |sx: f32, sy: f32, sz: f32| c + vec3(h.x * sx, h.y * sy, h.z * sz);
        let faces = [
            [p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)],
            [p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)],
            [p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)],
            [p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.)],
            [p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)],
            [p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)],
        ];
        for f in faces {
            t.push([f[0], f[1], f[2]]);
            t.push([f[0], f[2], f[3]]);
        }
        self.tris(&t, color);
    }
    pub fn cylinder(&self, base: Vec3, r: f32, h: f32, color: Color) {
        let seg = 12;
        let col: [u8; 4] = color.into();
        let mut vs = vec![];
        let mut idx = vec![];
        for k in 0..=seg {
            let a = k as f32 / seg as f32 * TAU;
            let n = vec4(a.cos(), 0.0, a.sin(), 0.0);
            let p = vec3(a.cos() * r, 0.0, a.sin() * r);
            vs.push(Vertex { position: base + p, uv: vec2(0.5, 0.5), color: col, normal: n });
            vs.push(Vertex { position: base + p + vec3(0.0, h, 0.0), uv: vec2(0.5, 0.5), color: col, normal: n });
        }
        for k in 0..seg {
            let i = (k * 2) as u16;
            idx.extend_from_slice(&[i, i + 1, i + 2, i + 1, i + 3, i + 2]);
        }
        draw_mesh(&Mesh { vertices: vs, indices: idx, texture: None });
    }
    pub fn crystal(&self, c: Vec3, r: f32, spin: f32, color: Color) {
        let top = c + vec3(0.0, r * 1.5, 0.0);
        let bot = c - vec3(0.0, r * 1.5, 0.0);
        let mut ring = vec![];
        for k in 0..4 {
            let a = spin + k as f32 * PI / 2.0;
            ring.push(c + vec3(a.cos() * r, 0.0, a.sin() * r));
        }
        let mut t = vec![];
        for k in 0..4 {
            let a = ring[k];
            let b = ring[(k + 1) % 4];
            t.push([top, a, b]);
            t.push([bot, b, a]);
        }
        self.tris(&t, color);
    }

    fn quad(&self, tex: &Texture2D, v: [Vec3; 4], color: Color) {
        let c: [u8; 4] = color.into();
        let uvs = [vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0)];
        let vs: Vec<Vertex> = (0..4)
            .map(|i| Vertex { position: v[i], uv: uvs[i], color: c, normal: vec4(0.0, 1.0, 0.0, 0.0) })
            .collect();
        draw_mesh(&Mesh { vertices: vs, indices: vec![0, 1, 2, 0, 2, 3], texture: Some(tex.clone()) });
    }
    /// camera-facing sprite
    pub fn sprite(&self, tex: &Texture2D, cam: &Cam, c: Vec3, w: f32, h: f32, color: Color) {
        let r = cam.right() * (w * 0.5);
        let u = cam.up2() * (h * 0.5);
        self.quad(tex, [c - r + u, c + r + u, c + r - u, c - r - u], color);
    }
    /// vertical beam that turns only around the Y axis
    pub fn beam(&self, tex: &Texture2D, cam: &Cam, base: Vec3, w: f32, h: f32, color: Color) {
        let mut f = cam.fwd();
        f.y = 0.0;
        let f = f.normalize_or_zero();
        let r = f.cross(Vec3::Y).normalize_or_zero() * (w * 0.5);
        let t = base + vec3(0.0, h, 0.0);
        self.quad(tex, [t - r, t + r, base + r, base - r], color);
    }
    /// quad lying on the floor, rotated around Y
    pub fn decal(&self, tex: &Texture2D, c: Vec3, half: f32, rot: f32, color: Color) {
        let p = |x: f32, z: f32| {
            let v = rot2(vec2(x, z), rot);
            c + vec3(v.x * half, 0.0, v.y * half)
        };
        self.quad(tex, [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)], color);
    }
    pub fn floor_quad(&self, cols: f32, rows: f32, color: Color) {
        let u = cols / MAXC as f32;
        let v = rows / MAXR as f32;
        let c: [u8; 4] = color.into();
        let pts = [(vec3(0.0, 0.0, 0.0), vec2(0.0, 0.0)), (vec3(cols, 0.0, 0.0), vec2(u, 0.0)), (vec3(cols, 0.0, rows), vec2(u, v)), (vec3(0.0, 0.0, rows), vec2(0.0, v))];
        let vs: Vec<Vertex> = pts.iter().map(|(p, uv)| Vertex { position: *p, uv: *uv, color: c, normal: vec4(0.0, 1.0, 0.0, 0.0) }).collect();
        draw_mesh(&Mesh { vertices: vs, indices: vec![0, 1, 2, 0, 2, 3], texture: Some(self.floor.clone()) });
    }
    pub fn plain_quad(&self, c: Vec3, half: f32, color: Color) {
        let vs: Vec<Vertex> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|(x, z)| Vertex {
                position: c + vec3(x * half, 0.0, z * half),
                uv: vec2(0.5, 0.5),
                color: color.into(),
                normal: vec4(0.0, 1.0, 0.0, 0.0),
            })
            .collect();
        draw_mesh(&Mesh { vertices: vs, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }
}
