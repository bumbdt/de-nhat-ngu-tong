// Nhân dạng (hóa hình): giao nhân nửa người nửa cá. Phần người là tranh vẽ sẵn chia lớp (assets/nguoi.png, nguồn ở tools/nhan_dang),
// nhuộm màu tóc và vây theo từng con; phần đuôi dùng chính shader thân cá nên giữ nguyên vảy, hoa văn và phẩm.
use crate::draw::{alpha, mix, Gfx};
use crate::fish::{Fish, Look};
use crate::fx::{grid, pack, vx};
use crate::nguoi_bang::BANG;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, MipmapFilterMode, TextureParams, TextureWrap};
use macroquad::prelude::*;

const VS: &str = r#"#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; attribute vec4 normal;
varying highp vec2 uv; varying lowp vec4 col; varying lowp vec3 col2; varying highp vec2 inf; varying highp vec2 pos;
uniform mat4 Model; uniform mat4 Projection;
void main() {
  gl_Position = Projection * Model * vec4(position, 1.0); uv = texcoord; col = color0 / 255.0; pos = position.xy;
  float p = normal.x; float r = floor(p / 65536.0); p -= r * 65536.0; float g = floor(p / 256.0); col2 = vec3(r, g, p - g * 256.0) / 255.0; inf = normal.yz;
}"#;
const FS: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv; varying lowp vec4 col; varying lowp vec3 col2; varying highp vec2 inf; varying highp vec2 pos;
uniform sampler2D Texture; uniform vec4 _Time;
vec3 nh(vec3 t, float g) { return g < 0.5 ? t * 2.0 * g : mix(t, vec3(1.0), 2.0 * g - 1.0); }
void main() {
  vec4 a = texture2D(Texture, uv); vec3 m = texture2D(Texture, vec2(uv.x, 0.75 + uv.y / 3.0)).rgb; vec3 c = a.rgb / max(a.a, 0.004); float g = dot(c, vec3(0.3333)); float t = _Time.x;
  vec3 o = c * (1.0 - clamp(m.r + m.g, 0.0, 1.0)) + nh(col.rgb, g) * m.r + nh(col2, g) * m.g; o += o * m.b * (0.35 + 0.35 * sin(t * 2.2));
  vec2 q = pos * 0.02; float k = 0.0; for (int i = 0; i < 2; i++) { float z = float(i); q += vec2(sin(q.y * 1.3 + t * 0.7 + z), cos(q.x * 1.2 - t * 0.6 + z * 1.7)) * 0.8; k += abs(sin(q.x) * cos(q.y)); } k = max(0.0, 1.0 - k); o += o * (1.0 - o) * k * k * 0.42;
  o = mix(o, vec3(1.0), inf.y) * inf.x; gl_FragColor = vec4(o * a.a, a.a) * col.a;
}"#;

pub struct Ve { pub m: Option<Material>, pub t: Texture2D }
pub fn load() -> Option<Ve> {
    let t0 = get_time();
    let im = match Image::from_file_with_format(include_bytes!("../assets/nguoi.png"), Some(ImageFormat::Png)) { Ok(i) => i, Err(e) => { crate::nhatky::loi(format!("Không đọc được ảnh nhân dạng: {:?}", e)); return None; } };
    let t = unsafe { let c = get_internal_gl().quad_context;
        let id = c.new_texture_from_data_and_format(&im.bytes, TextureParams { width: im.width as u32, height: im.height as u32, wrap: TextureWrap::Clamp, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, allocate_mipmaps: true, ..Default::default() });
        c.texture_generate_mipmaps(id); c.texture_set_min_filter(id, FilterMode::Linear, MipmapFilterMode::Linear); Texture2D::from_miniquad_texture(id) };
    let b = BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
    let m = if std::env::var("NGU_NOFX").is_ok() { None } else { match load_material(ShaderSource::Glsl { vertex: VS, fragment: FS }, MaterialParams { pipeline_params: PipelineParams { color_blend: Some(b), alpha_blend: Some(b), ..Default::default() }, ..Default::default() }) { Ok(m) => Some(m), Err(e) => { crate::nhatky::loi(format!("Shader nhân dạng không chạy: {:?}", e)); None } } };
    crate::nhatky::tin(format!("Nạp tranh nhân dạng {:.0} ms", (get_time() - t0) * 1000.0)); Some(Ve { m, t })
}

/// dáng của một nhân dạng: vai trò, nam hay nữ, có sừng rồng không
#[derive(Clone, Debug)]
pub struct Dang { pub hh: String, pub nu: bool, pub sung: bool }
/// nam hay nữ: theo lựa chọn của người chơi, chưa chọn thì cố định theo mã của con cá
pub fn nu(f: &Fish) -> bool { match f.gt { 1 => false, 2 => true, _ => f.id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) / 3 % 2 == 1 } }
pub fn dang(f: &Fish) -> Dang { Dang { hh: f.hh.clone(), nu: nu(f), sung: f.cg >= 8 || f.hl > 0 } }
/// chiều cao phần trên tâm, tính theo size (để đặt nhãn phía trên đầu)
pub const DINH: f32 = 1.62;
const TAM: f32 = 125.0; // tâm hình nằm dưới chân cổ bấy nhiêu điểm ảnh
const TILE: f32 = 1.0 / 215.0;

fn lum(c: Color) -> f32 { c.r * 0.3 + c.g * 0.59 + c.b * 0.11 }
/// màu tóc và màu vây, dải lụa
fn mau(lk: &Look) -> (Color, Color) {
    let a = if lk.m.len() >= 2 { lk.m[lk.m.len() / 2] } else { lk.a }; let a = if lum(a) > 0.72 || (a.r - a.b).abs() < 0.08 { mix(a, lk.k, 0.5) } else { a };
    let toc = if lk.r >= 4 { mix(Color::new(0.80, 0.85, 0.95, 1.0), a, 0.28) } else { mix(Color::new(0.10, 0.09, 0.14, 1.0), a, 0.50) };
    let f = if lk.fm.len() >= 2 { lk.fm[lk.fm.len() / 2] } else { lk.f }; let l = lum(f); let f = if l < 0.42 { mix(f, WHITE, (0.42 - l) * 0.9) } else { f }; (toc, f)
}
fn cr(p: &[Vec2], u: f32) -> Vec2 { let n = p.len() as i32; let z = u.clamp(0.0, 1.0) * (n - 1) as f32; let i = (z.floor() as i32).min(n - 2); let q = z - i as f32; let g = |j: i32| if j < 0 { p[0] * 2.0 - p[1] } else if j >= n { p[n as usize - 1] * 2.0 - p[n as usize - 2] } else { p[j as usize] }; let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2)); (b * 2.0 + (c - a) * q + (a * 2.0 - b * 5.0 + c * 4.0 - d) * q * q + (b * 3.0 - a - c * 3.0 + d) * q * q * q) * 0.5 }
fn lp(v: &[f32], u: f32) -> f32 { let z = u.clamp(0.0, 1.0) * (v.len() - 1) as f32; let i = (z.floor() as usize).min(v.len() - 2); let q = z - i as f32; let q = q * q * (3.0 - 2.0 * q); v[i] + (v[i + 1] - v[i]) * q }
fn rot(p: Vec2, o: Vec2, a: f32) -> Vec2 { let d = p - o; let (c, s) = (a.cos(), a.sin()); o + vec2(d.x * c - d.y * s, d.x * s + d.y * c) }

impl Gfx {
    /// vẽ một nhân dạng. (x, y): tâm hình; size: nửa thân cá; face từ -1 tới 1; t: nhịp bơi; tilt: góc nghiêng; sang: 0..1 loé trắng lúc vừa hóa hình
    pub fn nguoi(&self, k: &str, lk: &Look, d: &Dang, x: f32, y: f32, size: f32, face: f32, t: f32, tilt: f32, dim: f32, sang: f32) {
        let Some(ve) = &self.ng else { self.fish(k, lk, x, y, size, face, t, tilt, dim); return };
        let z = size * TILE; let s = self.s; let fc = if face.abs() < 0.16 { 0.16 * if face < 0.0 { -1.0 } else { 1.0 } } else { face };
        let lac = (t * 1.1).sin() * 0.018 + 0.05; let (cs, sn) = ((tilt * 0.40 * if face < 0.0 { -1.0 } else { 1.0 } + lac).cos(), (tilt * 0.40 * if face < 0.0 { -1.0 } else { 1.0 } + lac).sin());
        let nhun = (t * 1.5).sin() * 5.0;
        let tp = |p: Vec2| -> Vec2 { let (px, py) = (p.x + 12.0, p.y - TAM + nhun); vec2(x + (px * cs - py * sn) * z * fc, y + (px * sn + py * cs) * z) * s };
        let (c1, c2) = mau(lk); let br = 0.3 + 0.7 * dim; let nn = vec4(pack(c2), br, sang, 0.0); let ct = if ve.m.is_some() { alpha(c1, 1.0) } else { WHITE };
        let nho = z * s < 0.22; // hình quá nhỏ thì bớt lưới
        let manh = |ten: &str, f: &dyn Fn(Vec2) -> Vec2| {
            let Some((_, r)) = BANG.iter().find(|b| b.0 == ten) else { return }; let r = r.map(|v| v as f32); let (nx, ny) = if nho { (5, 5) } else { (((r[2] / 26.0) as usize).clamp(4, 11), ((r[3] / 26.0) as usize).clamp(4, 13)) };
            let mut vs = Vec::with_capacity((nx + 1) * (ny + 1)); for j in 0..=ny { let v = j as f32 / ny as f32; for i in 0..=nx { let u = i as f32 / nx as f32; let p = f(vec2(r[4] + u * r[2], r[5] + v * r[3])); vs.push(vx(tp(p), (r[0] + u * r[2]) / 2048.0, (r[1] + v * r[3]) / 2048.0, ct, nn)); } }
            let w = nx + 1; let mut ids: Vec<u16> = Vec::with_capacity(nx * ny * 6); for i in 0..ny { for j in 0..nx { let a = (i * w + j) as u16; let b = a + w as u16; ids.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]); } }
            draw_mesh(&Mesh { vertices: vs, indices: ids, texture: Some(ve.t.weak_clone()) });
        };
        // vải và tóc: càng xa gốc càng bay, ngọn trễ nhịp hơn gốc
        let bay = |o: Vec2, l: f32, am: f32, sp: f32, ph: f32| move |p: Vec2| -> Vec2 { let q = (p - o).length() / l; let w = q.powf(1.6) * am; p + vec2((t * sp - q * 3.4 + ph + 1.2).sin() * w * 0.55, (t * sp - q * 3.4 + ph + p.x * 0.006).sin() * w) };
        let dau_o = vec2(4.0, -28.0); let gat = (t * 0.9 + 0.6).sin() * 0.022; let tho = |p: Vec2| vec2(p.x + (p.x - 2.0) * 0.012 * (t * 1.5).sin() * (1.0 - ((p.y - 70.0) / 80.0).powi(2)).max(0.0), p.y);
        let gan_o = vec2(-54.0, 34.0); let xa_o = vec2(44.0, 34.0); let ga = (t * 1.3 + 0.4).sin() * 0.030; let xg = (t * 1.3 + 1.9).sin() * 0.034; let vai = d.hh.as_str(); let g01 = d.nu as usize;
        let truoc = |v: bool| { if let (Some(m), true) = (&ve.m, v) { gl_use_material(m); } }; let sau = || if ve.m.is_some() { gl_use_default_material(); };
        // ---- lớp sau lưng
        truoc(true);
        if matches!(vai, "tuong" | "ve") { manh(&format!("choang_{}", vai), &bay(vec2(-10.0, 20.0), 330.0, 26.0, 1.9, 0.5)); }
        manh(if d.nu { "toc_1" } else { "toc_0" }, &|p| bay(vec2(4.0, -110.0), 330.0, 24.0, 2.1, 0.0)(rot(p, dau_o, gat * (1.0 - ((p.y + 60.0) / 200.0).clamp(0.0, 1.0)))));
        if vai == "sat" { manh("khan", &bay(vec2(-6.0, 2.0), 280.0, 24.0, 2.7, 1.0)); }
        manh(&format!("xa_{}", vai), &|p| { let p = rot(p, xa_o, xg); if matches!(vai, "su" | "tran") { let q = ((p.y - 60.0) / 130.0).max(0.0); p + vec2((t * 2.0 - q * 2.0).sin() * 9.0 * q * q, 0.0) } else { p } });
        sau();
        // ---- đuôi
        self.duoi(k, lk, z, s, t, dim, sang, &tp, if d.nu { 0.92 } else { 1.0 });
        // ---- lớp trước
        truoc(true);
        manh(&format!("vat_{}", vai), &|p| { let q = ((p.y - 176.0) / 150.0).max(0.0); let w = q.powf(1.3) * 13.0; p + vec2((t * 2.0 - q * 2.6 + p.x * 0.012).sin() * w - q * 3.0, (t * 2.0 - q * 2.2 + p.x * 0.02).cos() * w * 0.35) });
        manh(&format!("than_{}_{}", vai, g01), &tho);
        let dau = |p: Vec2| { let q = ((p.y + 36.0) / 110.0).max(0.0); rot(p, dau_o, gat) + vec2((t * 2.1 - q * 2.4 + p.x * 0.03).sin() * 11.0 * q.powf(1.5), 0.0) };
        if d.sung { manh("sung", &dau); }
        manh(&format!("dau_{}_{}", if vai == "sat" { "sat" } else { "su" }, g01), &dau);
        let nh = (t * 0.23 + lk.a.r * 7.0).fract(); if nh < 0.028 || (nh > 0.05 && nh < 0.068 && lk.a.g > 0.4) || dim < 0.6 { manh(if d.nu { "nham_1" } else { "nham_0" }, &dau); }
        manh(&format!("gan_{}", vai), &|p| { let p = rot(p, gan_o, if vai == "ve" { ga * 1.6 } else { ga }); if matches!(vai, "su" | "tran") { let q = ((p.y - 120.0) / 140.0).max(0.0); p + vec2((t * 1.9 - q * 2.2 + 0.7).sin() * 11.0 * q * q, 0.0) } else { p } });
        sau();
        if !nho && !self.lq && self.fx.is_some() && dim > 0.6 { self.thuat(vai, c2, z, t, &|p| tp(p) / s); }
    }
    /// chút linh quang riêng của từng vai trò
    fn thuat(&self, vai: &str, c: Color, z: f32, t: f32, tp: &dyn Fn(Vec2) -> Vec2) {
        match vai {
            "tran" => { let p = tp(vec2(160.0, 6.0)); self.fx_circle(p.x, p.y, 62.0 * z, 0.94, alpha(mix(c, WHITE, 0.25), 0.95)); self.fx_aura(p.x, p.y, 78.0 * z, alpha(c, 0.55), WHITE, 3, 2.0); self.fx_star(p.x, p.y, 26.0 * z * (1.0 + 0.2 * (t * 2.6).sin()), alpha(WHITE, 0.8)); }
            "su" => for i in 0..4 { let q = (t * 0.16 + i as f32 * 0.27).fract(); let p = tp(vec2(150.0 + q * 60.0 + (t + i as f32 * 2.0).sin() * 10.0, -40.0 - q * 70.0 + i as f32 * 14.0)); self.fx_star(p.x, p.y, 15.0 * z * (q * 3.14).sin(), alpha(mix(c, WHITE, 0.4), 0.9)); },
            "tuong" => { let p = tp(vec2(155.0, -262.0)); self.fx_star(p.x, p.y, (24.0 + 10.0 * (t * 1.9).sin()) * z, alpha(hex2(1.0, 0.92, 0.7), 0.85)); }
            "sat" => { let q = (t * 0.30).fract(); let p = tp(vec2(131.0 + 72.0 * (q * 2.0).min(1.0), 24.0 - 88.0 * (q * 2.0).min(1.0))); self.fx_star(p.x, p.y, 26.0 * z * ((1.0 - q * 2.0).max(0.0) * q * 8.0).min(1.0), alpha(WHITE, 0.95)); }
            _ => { let p = tp(vec2(123.0, 86.0)); self.fx_star(p.x, p.y, (30.0 + 9.0 * (t * 1.7).sin()) * z, alpha(mix(c, WHITE, 0.3), 0.75)); }
        }
    }
    /// đuôi cá dài uốn chữ S, vây đuôi voan
    fn duoi(&self, k: &str, lk: &Look, z: f32, s: f32, t: f32, dim: f32, sang: f32, tp: &dyn Fn(Vec2) -> Vec2, mh: f32) {
        let song = [vec2(2.0, 150.0), vec2(5.0, 214.0), vec2(2.0, 280.0), vec2(-20.0, 344.0), vec2(-70.0, 394.0), vec2(-136.0, 408.0)]; let be = [37.0, 43.0, 40.0, 30.5, 20.5, 13.0];
        let sp = |q: f32| -> Vec2 { let p = cr(&song, q); let w = q.powf(1.7) * 30.0; p + vec2((t * 2.3 - q * 3.6).sin() * w * (1.0 - q * 0.45), (t * 2.3 - q * 3.6).sin() * w * q * 0.9) };
        let huong = |q: f32| (sp((q + 0.02).min(1.0)) - sp((q - 0.02).max(0.0))).normalize_or_zero();
        let nb = |q: f32| { let d = huong(q); vec2(-d.y, d.x) }; // phía lưng (trái, trên)
        let dv = |c: Color| { let g = 0.3 + 0.7 * dim; let c = mix(c, WHITE, sang); Color::new(c.r * g, c.g * g, c.b * g, 1.0) };
        let (f0, f1) = if lk.fm.len() >= 2 { (*lk.fm.last().unwrap(), lk.fm[0]) } else { (mix(lk.f, lk.a, 0.35), mix(lk.f, WHITE, 0.25)) }; let (f0, f1) = (dv(mix(f0, lk.a, 0.2)), dv(f1));
        let grad = |v: &Vec<Color>, q: f32| { let z = q * (v.len() - 1) as f32; let i = (z.floor() as usize).min(v.len() - 2); mix(v[i], v[i + 1], z - i as f32) };
        let mau_than = |u: f32, v: f32| { let (a, b) = if lk.m.len() >= 2 { let c = grad(&lk.m, u); (mix(c, BLACK, 0.10), mix(c, lk.b, 0.6)) } else { (mix(lk.a, BLACK, 0.08), lk.b) }; let q = ((v + 0.55) / 1.35).clamp(0.0, 1.0); dv(mix(a, b, q * q * (3.0 - 2.0 * q))) };
        let seed = (k.bytes().map(|b| b as u32).sum::<u32>() + (lk.a.r * 91.0) as u32 + (lk.f.g * 57.0) as u32) % 64; let det = ((40.0 * z * s - 4.0) / 14.0).clamp(0.0, 0.9); let sw = seed as f32 + 64.0 * lk.r as f32 + det;
        let pat = match lk.p.as_str() { "dot" => 1.0, "band" => 2.0, "tiger" => 3.0, "patch" => 4.0, "line" | "stripe" => 5.0, "flame" => 6.0, "star" => 7.0, _ => 0.0 };
        let ve = || {
            let to = |tia: usize, seg: usize, nr: f32, c: Color, f: &dyn Fn(f32, f32) -> Vec2| { let n = vec4(1.0 + 32.0 * nr, pack(f1), t % 100.0, sw); let mut vs = Vec::with_capacity((tia + 1) * (seg + 1)); for i in 0..=tia { let a = i as f32 / tia as f32; for j in 0..=seg { let q = j as f32 / seg as f32; vs.push(vx(tp(f(a, q)), q, a, c, n)); } } grid(vs, seg + 1); };
            // vây đuôi: hai thuỳ dài như voan, chồng hai lớp
            let doi: &[f32] = if lk.x.contains('k') { &[-0.42, 0.42] } else { &[0.0] }; let e = sp(1.0); let h = huong(0.97); let goc = h.y.atan2(h.x);
            for &off in doi { for lop in 0..2 { let l0 = if lop == 0 { 1.18 } else { 0.80 };
                to(30, 10, 12.0, if lop == 0 { mix(f0, BLACK, 0.12) } else { f0 }, &|a, q| { let kq = a * 2.0 - 1.0; let rr = 176.0 * l0 * (0.50 + 0.62 * kq.abs().powf(1.35) + 0.05 * (kq * 15.0 + lop as f32).cos()); let g = goc + 0.10 + kq * (0.98 - 0.12 * lop as f32) * (0.50 + 0.50 * q) + off + (t * 2.3 - 3.6 - q * 1.7).sin() * 0.30 * q.sqrt() - kq * q * q * 0.34; let b = e - h * 26.0 + nb(0.98) * kq * 15.0 * (1.0 - q * q); let r = rr * q; b + vec2(g.cos(), g.sin()) * r + vec2(0.0, (t * 3.0 - q * 4.6 + kq * 3.2).sin() * 11.0 * q * q) }); } }
            // vây lưng đuôi
            to(16, 5, 9.0, f0, &|a, q| { let u = 0.44 + 0.40 * a; let hh = (3.14159 * (0.08 + 0.84 * a.powf(0.8))).sin().max(0.0).powf(0.8) * 40.0 * lk.d.clamp(0.6, 1.8); sp(u) + nb(u) * (lp(&be, u) * mh * 0.86 + hh * q) + huong(u) * q * q * 30.0 + nb(u) * (t * 3.2 + a * 5.0 - q * 2.5).sin() * 4.0 * q });
            // vây hông hai bên
            for (sd, c) in [(1.0f32, mix(f0, BLACK, 0.25)), (-1.0, f0)] { to(14, 6, 8.0, c, &|a, q| { let u = 0.10 + 0.13 * a; let g = 0.62 + 0.62 * a + (t * 2.0 + sd - q * 1.5).sin() * 0.13 * q; let l = 104.0 * (0.50 + 0.62 * (a * 2.9).sin() + 0.05 * (a * 26.0).cos()) * q; let n = nb(u) * sd; let d = huong(u); sp(u) + n * lp(&be, u) * mh * 0.86 + (n * (1.0 - g * 0.5) + d * g) * l + d * q * q * 34.0 - n * q * q * 20.0 * a + n * (t * 2.6 - q * 3.0 + a * 4.0).sin() * 6.0 * q * q }); }
            // thân đuôi
            let n = vec4(32.0 * pat, pack(dv(lk.k)), t % 100.0, sw); let (m, w) = (34, 9); let mut vs = Vec::with_capacity((m + 1) * w);
            for i in 0..=m { let q = i as f32 / m as f32; let u = 0.735 * (1.0 - q) + 0.03; let (o, nn, b) = (sp(q), nb(q), lp(&be, q) * mh * if q > 0.90 { (1.0 - 0.92 * ((q - 0.90) / 0.10).powi(2)).sqrt() } else { 1.0 }); // cuối đuôi thon tròn, vây xòe ra từ hai bên
                for j in 0..w { let v = j as f32 / (w - 1) as f32 * 2.0 - 1.0; vs.push(vx(tp(o - nn * v * b), u, v, mau_than(u, v), n)); } }
            grid(vs, w);
        };
        if let Some(m) = &self.fx { gl_use_material(m); ve(); gl_use_default_material(); } else {
            let to = |c: Color, a: Vec2, b: Vec2, d: Vec2| draw_triangle(tp(a), tp(b), tp(d), c); let e = sp(1.0); let h = huong(0.97); let n = nb(0.98); to(alpha(f0, 0.8), e, e + h * 60.0 + n * 100.0, e + h * 50.0); to(alpha(f0, 0.8), e, e + h * 60.0 - n * 100.0, e + h * 50.0);
            for i in 0..24 { let (p, q) = (i as f32 / 24.0, (i + 1) as f32 / 24.0); let (a, b) = (nb(p) * lp(&be, p) * mh, nb(q) * lp(&be, q) * mh); for (v0, v1) in [(-1.0f32, 0.0f32), (0.0, 1.0)] { let c = mau_than(0.735 * (1.0 - p), (v0 + v1) / 2.0); to(c, sp(p) - a * v0, sp(p) - a * v1, sp(q) - b * v0); to(c, sp(p) - a * v1, sp(q) - b * v0, sp(q) - b * v1); } }
        }
    }
}
fn hex2(r: f32, g: f32, b: f32) -> Color { Color::new(r, g, b, 1.0) }

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn du_bo_phan() { // mọi vai trò, cả nam lẫn nữ, đều có đủ tranh
        let co = |n: String| assert!(BANG.iter().any(|b| b.0 == n), "thiếu tranh {}", n);
        for (k, _, _) in crate::deba::HH { for p in ["xa", "gan", "vat"] { co(format!("{}_{}", p, k)); } for g in 0..2 { co(format!("than_{}_{}", k, g)); co(format!("dau_{}_{}", if k == "sat" { "sat" } else { "su" }, g)); } if matches!(k, "tuong" | "ve") { co(format!("choang_{}", k)); } }
        for n in ["sung", "toc_0", "toc_1", "khan", "nham_0", "nham_1"] { co(n.into()); }
        for (n, r) in BANG { assert!(r[0] >= 0 && r[1] >= 0 && r[0] + r[2] <= 2048 && r[1] + r[3] <= 1536, "{} tràn ảnh", n); }
    }
    #[test]
    fn nam_nu_on_dinh() { let mut f = Fish::new("koi"); let a = nu(&f); assert_eq!(a, nu(&f.clone())); f.gt = 1; assert!(!nu(&f)); f.gt = 2; assert!(nu(&f)); let j = serde_json::to_string(&f).unwrap(); let g: Fish = serde_json::from_str(&j).unwrap(); assert_eq!(g.gt, 2); }
}
