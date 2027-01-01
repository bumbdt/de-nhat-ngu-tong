// Bộ shader: ghép mã trong fx.rs thành ba shader và tự chọn shader cho từng lưới.
//
// Card đồ họa điện thoại dành thanh ghi cho mỗi điểm ảnh theo nhánh nặng nhất của cả shader, dù điểm ảnh đó chỉ đi nhánh nhẹ.
// Một shader ôm hết mọi loại hình thì vẽ một chữ cái cũng tốn chỗ như vẽ vảy cá mặc thiên y, card chạy được rất ít đợt cùng lúc.
// Đo bằng trình biên dịch Adreno của Mesa (rt/ir3.py, chip Adreno 750 của Xiaomi 14), "đợt" là số nhóm 128 điểm ảnh chạy song song:
//   gộp hết: 43 thanh ghi, 2 đợt; nhẹ: 12 thanh ghi, 8 đợt; thường: 16 thanh ghi, 6 đợt; thiên y: 24 thanh ghi, 4 đợt.
use crate::fx::{CAY, FS, VS};
use macroquad::prelude::*;
use std::cell::{Cell, RefCell};

/// loại hình k (thuộc tính normal.x) gọi hàm nào trong fx.rs
const GOI: [&str; 32] = [
    "phang(t)", "fin(t)", "aura(t)", "eye(t)", "circ(t)", "trail(t)", "star()", "water(t)", "floorl(t)", "rock(t)", "slash(inf.z)", "flame(t)", "wavek(t)", "bolt()", "ringk()", "shieldk(t)",
    "cloud(t)", "vortex(t)", "pillar(t)", "egg(t)", "giao(t)", "giao(t)", "chu()", "bieu()", "hop(t)", "canh()", "nui()", "nui()", "quai()", "ca(t)", "chieu(t)", "ca(t)",
];
/// loại hình rẻ: phông cảnh, mặt nước, khung, chữ, biểu tượng, tranh chiêu. Chiếm phần lớn diện tích màn hình
const NHE: [u8; 11] = [0, 4, 6, 7, 14, 22, 23, 24, 25, 28, 30];
/// thứ tự trong SH: nhẹ, thường (mọi loại trừ cá mặc thiên y), thiên y
const BO_NHE: usize = 0;
const BO_THUONG: usize = 1;
const BO_Y: usize = 2;
const BO_DQ: usize = 3; // bốn bộ thiên y độc bản: gộp chung thì shader thiên y cần gấp đôi thanh ghi, chip chạy chậm đi một nửa
const DQ_TU: u32 = 23; // chất liệu từ số này trở đi thuộc bộ độc bản
const TEN: [&str; 4] = ["nhẹ", "thường", "thiên y", "độc bản"];
/// ảnh gắn sẵn cho shader (ngoài ảnh của lệnh vẽ)
const ANH: [&str; 9] = ["Ng", "Chu", "Bt", "Cn", "Ln", "Bs", "Ca", "Ch", "Nz"];

struct Sh { m: Material, anh: Vec<&'static str> }
thread_local! {
    static SH: RefCell<Vec<Sh>> = const { RefCell::new(Vec::new()) };
    static DANG: Cell<usize> = const { Cell::new(BO_THUONG) };
}

// ---------- ghép mã ----------
/// bỏ ghi chú và dòng trống: chuẩn GLSL ES chỉ cho phép chữ ASCII, có máy từ chối cả trong ghi chú
fn gon(s: &str) -> String { s.lines().map(|l| l.split("//").next().unwrap_or("").trim_end()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n") }
/// giữ phần dành cho cá thường hay cá mặc thiên y (#ifdef THIEN_Y, #ifndef THIEN_Y, #endif; không lồng nhau)
fn loc(fs: &str, y: bool) -> String {
    let mut trong: Option<bool> = None; let mut o = String::new(); // đang ở trong phần chọn: giữ hay bỏ
    for l in fs.lines() { match l { "#ifdef THIEN_Y" => trong = Some(y), "#ifndef THIEN_Y" => trong = Some(!y), "#endif" if trong.is_some() => trong = None, _ if trong != Some(false) => { o += l; o.push('\n'); } _ => {} } }
    o
}
/// các hàm trong mã, theo thứ tự: (tên, nguyên văn)
fn ham(fs: &str) -> Vec<(&str, &str)> {
    let mut o = vec![]; let mut p = 0;
    for l in fs.lines() {
        let dau = p; p += l.len() + 1; if l.starts_with([' ', '}', '#']) { continue; }
        let Some((_, sau)) = l.split_once(' ') else { continue }; let Some((ten, _)) = sau.split_once('(') else { continue }; if !ten.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { continue; }
        let (mut n, mut mo) = (0, false);
        for (i, c) in fs[dau..].char_indices() { match c { '{' => { n += 1; mo = true; } '}' => n -= 1, _ => {} } if mo && n == 0 { o.push((ten, &fs[dau..=dau + i])); break; } }
    }
    o
}
/// chọn nhánh theo số bằng cây nhị phân: 32 loại chỉ qua năm lần so thay vì mười mấy lần nối đuôi
fn cay(bien: &str, v: &[(f32, f32, String)]) -> String {
    if v.len() == 1 { return v[0].2.clone(); }
    let i = v.len() / 2; format!("if ({} < {:.1}) {{ {} }} else {{ {} }}", bien, (v[i - 1].1 + v[i].0) / 2.0, cay(bien, &v[..i]), cay(bien, &v[i..]))
}
/// `yk` trong fx.rs viết cho một phần thân; ở đây mỗi chất liệu tính luôn cả thân lẫn vây trong cùng một nhánh, để những con số nhiễu chung chỉ phải tính một lần
fn gop_yk(y: &str, dq: bool) -> String {
    let nh: Vec<&str> = y.lines().filter(|l| l.starts_with("  if (m <") || l.starts_with("  else ")).filter_map(|l| Some(l[l.find('{')? + 1..l.rfind('}')?].trim())).collect();
    let mot = |x: &str, b: &str, l: &str, ra: &str| format!("{{ vec3 b = {b}; float l = {l}; vec3 c = b * (0.50 + 0.95 * l); float w = 1.0; {x} {ra} }}");
    let v: Vec<_> = nh.iter().enumerate().map(|(i, x)| (i as f32 + 1.0, i as f32 + 1.0, format!("{} {}", mot(x, "b0", "l0", "cb = c; wy = w;"), mot(x, "f0", "g0", "cf = c;")))).filter(|q| (q.0 >= DQ_TU as f32) == dq).collect();
    format!("void yk(float m, vec3 b0, vec3 f0, vec3 k, float l0, float g0, float u, float cv, float t, out vec3 cb, out vec3 cf, out float wy) {{\n  vec2 p = vec2(u * 6.0, cv * 2.0);\n  {}\n}}", cay("m", &v))
}
/// mã đầy đủ của một shader chỉ gồm những loại hình `ks` và những hàm chúng cần
fn nguon(fs: &str, ks: &[u8], dq: bool) -> String {
    let fs = loc(fs, ks[0] == CAY as u8); let h = ham(&fs);
    let mut v: Vec<(f32, f32, String)> = vec![]; for &k in ks { let g = format!("o = {};", GOI[k as usize]); match v.last_mut() { Some(q) if q.2 == g => q.1 = k as f32, _ => v.push((k as f32, k as f32, g)) } }
    let tat = std::env::var("NGU_TAT").unwrap_or_default(); for t in tat.split(',').filter(|t| !t.is_empty()) { for q in v.iter_mut() { if q.2.starts_with(&format!("o = {}(", t)) { q.2 = "o = vec4(0.0);".into(); } } } // đo từng loại hình tốn bao nhiêu
    let main = format!("void main() {{\n  float t = _Time.x, k = inf.x; vec4 o;\n  {}\n  gl_FragColor = o;\n}}", cay("k", &v));
    let mut can = vec![false; h.len()]; let mut cho = vec![main.as_str()];
    while let Some(x) = cho.pop() { for (i, (ten, ma)) in h.iter().enumerate() { if !can[i] && goi(x, ten) { can[i] = true; cho.push(ma); } } }
    let mut o = fs[..fs.find("float h1(").unwrap_or(0)].to_string(); for (i, (ten, ma)) in h.iter().enumerate() { if can[i] { if *ten == "yk" { o += &gop_yk(ma, dq); } else { o += ma; } o.push('\n'); } }
    o + &main
}
/// trong x có gọi hàm này không
fn goi(x: &str, ten: &str) -> bool { x.match_indices(ten).any(|(i, _)| x[i + ten.len()..].starts_with('(') && !x[..i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')) }

/// bảng số ngẫu nhiên của hàm ns: đúng bằng h1 ở từng nút lưới, 64 hàng và cột cuối dành cho tọa độ âm
fn bang_nhieu() -> Vec<u8> {
    let le = |v: f32| v - v.floor(); let h1 = |x: f32, y: f32| { let (a, b) = (le(x * 0.1031), le(y * 0.1130)); let d = a * (b + 33.33) + b * (a + 33.33); let (a, b) = (a + d, b + d); le((a + b) * a * 7.13) };
    let z = |i: usize| if i >= 448 { i as f32 - 512.0 } else { i as f32 };
    let mut v = Vec::with_capacity(512 * 512 * 4); for y in 0..512 { for x in 0..512 { let q = (h1(z(x), z(y)) * 255.0).round() as u8; v.extend_from_slice(&[q, q, q, 255]); } } v
}

// ---------- nạp ----------
/// dựng bốn shader; trả về shader thường để nơi khác biết là có hiệu ứng, hoặc None nếu máy không chạy được
pub fn load() -> Option<Material> {
    if std::env::var("NGU_NOFX").is_ok() { return None; }
    use macroquad::miniquad::{date::now, BlendFactor, BlendState, BlendValue, Equation, MipmapFilterMode, TextureParams, TextureWrap, UniformDesc, UniformType};
    let t0 = now();
    // alpha nhân sẵn: alpha 0 là ánh sáng cộng thêm, alpha 1 là vật thể đặc
    let b = BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
    // NGU_SH=src/fx.rs: thử mã sửa trong fx.rs mà không cần dựng lại game
    let ngoai = std::env::var("NGU_SH").ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| s.split("r#\"").nth(2).and_then(|x| x.split("\"#").next()).map(String::from));
    let cao = |v: f32| format!("{:.1}", 46.0 * v / 2048.0); let vs = gon(VS); let fs = gon(ngoai.as_deref().unwrap_or(FS)).replace("BSH", &format!("{:.1}", crate::boss_bang::CAO)).replace("CHK", &cao(crate::chieu_anh::CAO)).replace("CHR", &cao(crate::chieu_anh::RONG));
    debug_assert!(vs.is_ascii() && fs.is_ascii());
    let ghi = std::env::var("NGU_GHI_SH").ok(); let mut ma = vec![vs.clone()];
    let mut dung = |i: usize, ks: &[u8]| -> Option<Sh> {
        let fs = nguon(&fs, ks, i == BO_DQ); let anh: Vec<&str> = ANH.into_iter().filter(|a| fs.contains(&format!("texture2D({},", a))).collect(); ma.push(fs.clone());
        let r = load_material(ShaderSource::Glsl { vertex: &vs, fragment: &fs }, MaterialParams { pipeline_params: PipelineParams { color_blend: Some(b), alpha_blend: Some(b), ..Default::default() }, textures: anh.iter().map(|x| x.to_string()).collect(), uniforms: vec![UniformDesc::new("Sc", UniformType::Float1), UniformDesc::new("Tr", UniformType::Float4), UniformDesc::new("Da", UniformType::Float4)], ..Default::default() });
        match r { Ok(m) => Some(Sh { m, anh }), Err(e) => { eprintln!("shader {}: {:?}", TEN[i], e); crate::nhatky::loi(format!("Shader {} không chạy: {:?}", TEN[i], e)); None } }
    };
    let moi: Vec<u8> = (0..32).collect(); let nhe = dung(BO_NHE, &NHE); let mut thuong = dung(BO_THUONG, &moi[..CAY as usize]); let y = dung(BO_Y, &moi[CAY as usize..]); let dq = dung(BO_DQ, &moi[CAY as usize..]);
    if y.is_none() || dq.is_none() { thuong = dung(BO_THUONG, &moi); } // máy không dựng được shader thiên y: shader thường vẽ thay bằng cá thường
    if let Some(p) = ghi { let _ = std::fs::write(p, ma.join("\n=====\n")); }
    let q = thuong?; let thay = |s: Option<Sh>| s.unwrap_or_else(|| Sh { m: q.m.clone(), anh: q.anh.clone() }); let (nhe, y, dq) = (thay(nhe), thay(y), thay(dq)); let m = q.m.clone(); SH.with(|v| *v.borrow_mut() = vec![nhe, q, y, dq]);
    let id = unsafe { get_internal_gl().quad_context }.new_texture_from_data_and_format(&bang_nhieu(), TextureParams { width: 512, height: 512, wrap: TextureWrap::Repeat, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::None, ..Default::default() });
    gan("Nz", &Texture2D::from_miniquad_texture(id)); crate::nhatky::tin(format!("Dựng bốn shader {:.0} ms", (now() - t0) * 1000.0)); Some(m)
}
/// gắn một ảnh cho những shader có dùng nó
pub fn gan(ten: &str, t: &Texture2D) { SH.with(|v| for s in v.borrow().iter() { if s.anh.contains(&ten) { s.m.set_texture(ten, t.weak_clone()); } }) }

// ---------- chọn shader lúc vẽ ----------
/// đầu khung hình: báo tỉ lệ màn hình cho cả bốn rồi bật shader nhẹ
pub fn vao_khung(s: f32) { let (tr, da) = crate::phong::moi_truong(); SH.with(|v| for q in v.borrow().iter() { q.m.set_uniform("Sc", s); q.m.set_uniform("Tr", tr); q.m.set_uniform("Da", da); }); bat(BO_NHE); }
fn bat(i: usize) { SH.with(|v| if let Some(s) = v.borrow().get(i) { gl_use_material(&s.m); }); DANG.with(|d| d.set(i)); }
/// sắp vẽ một mảng rộng bấy nhiêu điểm ảnh bằng loại hình rẻ: từ một phần hai mươi màn hình thì đáng đổi sang shader nhẹ (mỗi lần đổi là thêm một lệnh vẽ)
pub fn mang_lon(dt: f32) { if dt > 0.05 * screen_width() * screen_height() && DANG.with(|d| d.get()) != BO_NHE { bat(BO_NHE); } }
/// thay cho draw_mesh của macroquad: tự chọn shader theo loại hình của lưới. Shader thiên y chỉ mượn đúng lúc vẽ con cá đó rồi trả lại ngay, vì nó không biết vẽ hình phẳng
pub fn draw_mesh(m: &Mesh) {
    let Some(q) = m.vertices.first() else { return }; let k = q.normal.x.rem_euclid(32.0) as u8; let dang = DANG.with(|d| d.get());
    if k == CAY as u8 { bat(if (q.normal.x / 32.0 + 0.001) as u32 % 64 >= DQ_TU { BO_DQ } else { BO_Y }); }
    else if !NHE.contains(&k) { if dang != BO_THUONG { bat(BO_THUONG); } }
    else if dang != BO_NHE && m.vertices.len() <= 130 { let (mut a, mut b) = (q.position, q.position); for v in &m.vertices { a = a.min(v.position); b = b.max(v.position); } mang_lon((b.x - a.x) * (b.y - a.y)); }
    if dem_to() { do_to(m, k); }
    macroquad::models::draw_mesh(m); if k == CAY as u8 { bat(BO_THUONG); }
}

// ---------- đo (NGU_TO_ANH=1): mỗi loại hình phải tô bao nhiêu điểm ảnh, bằng shader nào ----------
fn dem_to() -> bool { static S: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *S.get_or_init(|| std::env::var("NGU_TO_ANH").is_ok()) }
thread_local! { static TO: RefCell<[[f64; 32]; 4]> = const { RefCell::new([[0.0; 32]; 4]) }; }
fn do_to(m: &Mesh, k: u8) {
    let i = DANG.with(|d| d.get()); let p = |i: u16| { let v = m.vertices[i as usize].position; (v.x, v.y) };
    let dt: f64 = m.indices.chunks_exact(3).map(|c| dt_trong([p(c[0]), p(c[1]), p(c[2])], screen_width(), screen_height())).sum(); TO.with(|t| t.borrow_mut()[i][k as usize] += dt);
}
/// diện tích phần tam giác nằm trong màn hình
fn dt_trong(t: [(f32, f32); 3], w: f32, h: f32) -> f64 {
    let mut p: Vec<(f32, f32)> = t.to_vec();
    for (truc, gioi, dau) in [(0, 0.0, 1.0f32), (0, w, -1.0), (1, 0.0, 1.0), (1, h, -1.0)] {
        let d = |q: (f32, f32)| (if truc == 0 { q.0 } else { q.1 } - gioi) * dau; let mut o = vec![];
        for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); let (x, y) = (d(a), d(b)); if x >= 0.0 { o.push(a); } if (x >= 0.0) != (y >= 0.0) { let q = x / (x - y); o.push((a.0 + (b.0 - a.0) * q, a.1 + (b.1 - a.1) * q)); } }
        p = o; if p.len() < 3 { return 0.0; }
    }
    (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a.0 as f64 * b.1 as f64 - b.0 as f64 * a.1 as f64 }).sum::<f64>().abs() / 2.0
}
/// tổng đã đo, tính bằng số lần cả màn hình trong một khung
pub fn ke_to(khung: f64) -> String {
    if !dem_to() { return String::new(); } let man = (screen_width() * screen_height()) as f64 * khung.max(1.0);
    TO.with(|t| { let t = t.borrow(); let mut l: Vec<(usize, f64)> = (0..32).map(|k| (k, t.iter().map(|q| q[k]).sum::<f64>() / man)).filter(|x| x.1 > 0.004).collect(); l.sort_by(|a, b| b.1.total_cmp(&a.1));
        let bo: Vec<String> = (0..4).map(|i| format!("{} {:.2}", TEN[i], t[i].iter().sum::<f64>() / man)).collect(); format!("{:.2} màn ({}): {}", t.iter().flatten().sum::<f64>() / man, bo.join(", "), l.iter().map(|(k, v)| format!("{}={:.2}", k, v)).collect::<Vec<_>>().join(" ")) })
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn ghep_du_ma() {
        let fs = gon(FS); assert!(gon(VS).is_ascii() && fs.is_ascii(), "mã shader chỉ được có chữ ASCII");
        let h = ham(&fs); for g in GOI { let ten = g.split('(').next().unwrap(); assert!(h.iter().any(|x| x.0 == ten), "thiếu hàm {ten}"); }
        let thuong: Vec<u8> = (0..CAY as u8).collect();
        for (i, ks) in [&NHE[..], &thuong, &[CAY as u8]].iter().enumerate() {
            let s = nguon(&fs, ks, false); assert_eq!(s.matches('{').count(), s.matches('}').count(), "bộ {i} lệch ngoặc"); assert!(!s.contains("THIEN_Y"), "bộ {i} còn sót phần chọn");
            for &k in ks.iter() { assert!(goi(&s, GOI[k as usize].split('(').next().unwrap())); }
            assert_eq!(goi(&s, "yk"), i == 2, "chất liệu thiên y chỉ nằm trong bộ thiên y"); 
        }
        // hai mươi sáu chất liệu đều được chép sang bản gộp
        let y = h.iter().find(|x| x.0 == "yk").unwrap().1; let n = y.lines().filter(|l| l.starts_with("  if (m <") || l.starts_with("  else ")).count(); assert_eq!(n, 26); let d = |q| gop_yk(y, q).matches("cf = c;").count(); assert_eq!((d(false), d(true)), (DQ_TU as usize - 1, n + 1 - DQ_TU as usize));
    }
}
