// Bộ vẽ bằng shader: vảy cá có khối, vây mềm trong suốt, hào quang, pháp trận, ánh nước.
// Mọi hình của game (cả hình phẳng và chữ, loại 0) lấy hàm trong mã `FS` dưới đây; loại hình và màu phụ gói trong thuộc tính `normal`
// của đỉnh, tranh nhân dạng gắn sẵn ở ảnh `Ng`, trang chữ đầu ở `Chu`, biểu tượng ở `Bt`, tranh cảnh ở `Cn`. Nhờ vậy cả bể cá gom được vào vài lệnh vẽ thay vì cả trăm: mỗi lần đổi
// shader hay đổi ảnh là một lệnh vẽ mới. bosh.rs ghép các hàm này thành ba shader (nhẹ, thường, thiên y), sinh hàm main và chọn shader cho từng lưới.
// Quy ước để ghép được: mỗi hàm mở đầu ở cột 0 bằng "kiểu tên(", mỗi chất liệu của `yk` nằm gọn một dòng.
use crate::data::*;
use crate::draw::{alpha, mix, Gfx};
use macroquad::prelude::*;
pub use crate::bosh::{draw_mesh, gan, ke_to, load, mang_lon, vao_khung};

pub const VS: &str = r#"#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; attribute vec4 normal;
varying highp vec2 uv; varying lowp vec4 col; varying lowp vec3 col2; varying highp vec4 inf; varying highp vec2 pos;
uniform mat4 Model; uniform mat4 Projection;
void main() {
  gl_Position = Projection * Model * vec4(position, 1.0);
  uv = texcoord; col = color0 / 255.0; pos = position.xy;
  float p = normal.y; float r = floor(p / 65536.0); p -= r * 65536.0; float g = floor(p / 256.0); col2 = vec3(r, g, p - g * 256.0) / 255.0;
  float kind = mod(normal.x, 32.0); inf = vec4(kind, floor(normal.x / 32.0 + 0.001), normal.z, normal.w);
}"#;

pub const FS: &str = r#"#version 100
#extension GL_OES_standard_derivatives : enable
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv; varying lowp vec4 col; varying lowp vec3 col2; varying highp vec4 inf; varying highp vec2 pos;
uniform vec4 _Time; uniform sampler2D Texture; uniform sampler2D Ng; uniform sampler2D Chu; uniform sampler2D Bt; uniform sampler2D Cn; uniform sampler2D Ln; uniform sampler2D Bs; uniform sampler2D Ca; uniform sampler2D Ch; uniform sampler2D Nz; uniform float Sc; uniform vec4 Tr; uniform vec4 Da;
float h1(vec2 p) { p = fract(p * vec2(0.1031, 0.1130)); p += dot(p, p.yx + 33.33); return fract((p.x + p.y) * p.x * 7.13); }
float ns(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return texture2D(Nz, (i + f + 0.5) * 0.001953125).r; } // bang so ngau nhien tinh san bang h1, mot lan doc thay cho bon lan bam
float sdb(vec2 p, vec2 b, float r) { vec2 q = abs(p) - b + r; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r; }
float fb(vec2 p) { return ns(p) * 0.6 + ns(p * 2.1 + 7.3) * 0.28 + ns(p * 4.3 + 1.7) * 0.12; }
vec3 rain(float x) { return 0.5 + 0.5 * cos(6.2832 * (x + vec3(0.0, 0.33, 0.67))); }
float caus(vec2 p, float t) { vec2 q = p; float c = 0.0; for (int i = 0; i < 3; i++) { float k = float(i); q += vec2(sin(q.y * 1.3 + t * 0.7 + k), cos(q.x * 1.2 - t * 0.6 + k * 1.7)) * 0.8; c += abs(sin(q.x) * cos(q.y)); } c = 1.0 - c / 2.0; return c * c * c * step(0.0, c); }
// chinh mau kieu phim: tuong phan chu S, vung toi nga lam, vung sang nga am theo mau troi
vec3 gr(vec3 c) { c = clamp(c, 0.0, 1.0); float l = dot(c, vec3(0.30, 0.59, 0.11)); c = mix(c, c * c * (3.0 - 2.0 * c), 0.34 * Tr.a); return c * mix(vec3(0.88, 0.98, 1.09), vec3(1.05, 1.01, 0.96) * mix(vec3(1.0), Tr.rgb, 0.25), smoothstep(0.08, 0.72, l)); }
// phong canh: suong sang troi cham theo nhieu, van sang tren day, toi dan ve bon goc
vec3 nenc(vec3 c, vec2 p, float t) { c = gr(c) * (1.30 - 0.30 * Tr.a); float f = ns(p * vec2(3.0, 5.0) + vec2(t * 0.05, -t * 0.03)); c += Tr.rgb * (f - 0.35) * 0.10 * (1.0 - p.y); if (p.y > 0.80) c += Tr.rgb * c * caus(vec2((p.x - 0.5) * 9.0 / (0.45 + (1.0 - p.y)), p.y * 34.0), t) * smoothstep(0.80, 0.94, p.y) * 0.85; vec2 q = (p - vec2(0.5, 0.46)) * vec2(1.05, 0.92); return c * (1.0 - (0.30 + 0.62 * Tr.a) * smoothstep(0.16, 0.62, dot(q, q) * 1.25)); }

vec4 fin(float t) {
  float q = uv.x, y = uv.y; float n = 1.0 + inf.y; float sd = floor(inf.w); float rk = floor(sd / 64.0); float det = fract(inf.w) * 1.1;
  float ry = y * n; float ray = abs(fract(ry) - 0.5) * 2.0; float ray2 = abs(fract(ry * 2.0) - 0.5) * 2.0;
  float line = smoothstep(0.55, 1.0, ray) * (1.0 - q * 0.45) + smoothstep(0.6, 1.0, ray2) * smoothstep(0.35, 0.8, q) * 0.7;
  vec3 c = mix(col.rgb, col2, smoothstep(0.05, 0.95, q + (ns(vec2(ry, q * 3.0)) - 0.5) * 0.3));
  c *= 0.78 + 0.45 * line * det; c += (0.5 + 0.5 * sin(q * 9.0 - t * 2.4 + y * 5.0)) * 0.10;
  c = mix(c, c * (0.6 + 0.85 * rain(q * 0.8 + y * 0.5 - t * 0.06)), clamp(0.08 + rk * 0.07, 0.0, 0.45));
  float ed = smoothstep(0.80, 0.97, q); c += ed * (0.16 + 0.07 * rk) * (c + 0.3);
  float side = smoothstep(0.0, 0.035, y) * smoothstep(1.0, 0.965, y);
  float a = col.a * mix(0.93, 0.42 + 0.28 * line, smoothstep(0.0, 0.85, q)) * smoothstep(1.0, 0.955, q) * side;
  return vec4(c * a, a * 0.92);
}
vec4 aura(float t) {
  vec2 p = uv; float r = length(p); if (r > 1.0) return vec4(0.0); vec2 q = p / max(r, 0.001);
  float w = fb(vec2(q.x * 2.4 + 6.0 + inf.z, q.y * 2.4 + r * 3.0 - t * 0.9 + inf.z)); float w2 = ns(vec2(q.x * 4.0 + 5.0, q.y * 4.0 + r * 5.0 - t * 1.3));
  float g = pow(1.0 - r, 1.6) * 0.55; float f = smoothstep(0.42, 0.95, w * 0.75 + w2 * 0.45) * smoothstep(1.0, 0.55, r) * smoothstep(0.1, 0.6, r);
  vec3 c = mix(col.rgb, col2, f); return vec4(c * (g + f * 0.75) * col.a, 0.0);
}
float ln(float d, float w) { return smoothstep(w, w * 0.25, abs(d)); }
vec4 circ(float t) {
  vec2 p = uv; float r = length(p); if (r > 1.0) return vec4(0.0); float a = atan(p.y, p.x);
  float s = ln(r - 0.95, 0.018) + ln(r - 0.80, 0.013) + ln(r - 0.45, 0.012);
  float a1 = a + t * 0.35; float k = fract(a1 * 3.8197); s += step(0.83, r) * step(r, 0.92) * step(0.3, k) * step(k, 0.72) * step(0.4, h1(vec2(floor(a1 * 3.8197), 3.0))) * 0.75;
  float a2 = a - t * 0.5; for (int i = 0; i < 2; i++) { float q = a2 + float(i) * 1.0472; float m = mod(q, 2.0944) - 1.0472; s += ln(r * cos(m) - 0.40, 0.012) * step(r, 0.81) * 0.9; }
  s += smoothstep(0.25, 0.0, r) * 0.25; s *= 0.75 + 0.25 * sin(t * 2.0 + a * 2.0);
  return vec4(mix(col.rgb, vec3(1.0), 0.25) * s * col.a, 0.0);
}
// bản đồ: inf.z xám dần (khóa), inf.w ban đêm thì cửa sổ, lửa, đèn vẫn sáng
vec4 nui() {
  vec4 a = texture2D(Ln, uv); a.rgb = mix(a.rgb, vec3(dot(a.rgb, vec3(0.3, 0.59, 0.11)) * 0.86), inf.z); vec3 c = a.rgb * col.rgb;
  if (inf.w > 0.01) { float d = a.r - a.b; float e = smoothstep(0.62, 0.84, a.g) * smoothstep(0.05, 0.20, d) * smoothstep(0.82, 0.95, a.r) + smoothstep(0.86, 1.0, a.r) * smoothstep(0.50, 0.75, d) + 0.7 * smoothstep(0.72, 0.92, a.g) * smoothstep(0.18, 0.40, a.b - a.r); c = mix(c, min(a.rgb * 1.06, vec3(1.0)), min(e, 1.0) * inf.w); }
  return vec4(c, a.a) * col.a;
}
// boss: inf.z lóe trắng khi trúng đòn, inf.w tối dần thành bóng đen (chưa gặp)
// vien lua quanh boss: lay do che cua tranh o vong quanh diem nay, nhieu keo len thanh luoi lua. inf.z, inf.w la hai goc o tranh (2 diem anh mot nac)
vec4 vienq(float t) {
  vec2 lo = vec2(floor(inf.z / 4096.0), mod(inf.z, 4096.0)) * 2.0, hi = vec2(floor(inf.w / 4096.0), mod(inf.w, 4096.0)) * 2.0; vec2 p = uv * vec2(4096.0, BSH);
  float f = ns(p * vec2(0.026, 0.017) + vec2(t * 0.21, t * 1.35)), e = ns(p * 0.06 + vec2(-t * 0.5, t * 2.3)); p += vec2((e - 0.5) * 16.0, f * f * 52.0); float s = 0.0, k = 0.0;
  for (int i = 0; i < 6; i++) { float z = float(i) * 1.047; vec2 d = vec2(cos(z), sin(z)); vec2 q = p + d * 15.0; s += step(lo.x, q.x) * step(q.x, hi.x) * step(lo.y, q.y) * step(q.y, hi.y) * texture2D(Bs, q / vec2(4096.0, BSH)).a; q = p + d * 5.0; k += step(lo.x, q.x) * step(q.x, hi.x) * step(lo.y, q.y) * step(q.y, hi.y) * texture2D(Bs, q / vec2(4096.0, BSH)).a; }
  s *= 0.1667; k *= 0.1667; float m = s * s * 0.55 + k * 0.75; return vec4((col.rgb * m + mix(col.rgb, vec3(1.0), 0.55) * k * k * 0.45) * (0.72 + 0.5 * f) * col.a, 0.0); }
vec4 quai() { if (inf.y > 0.5) return vienq(_Time.x); vec4 a = texture2D(Bs, uv); vec3 c = a.rgb * col.rgb; c = mix(c, vec3(0.03, 0.05, 0.08) * a.a, inf.w); c = mix(c, vec3(a.a), inf.z); return vec4(c, a.a) * col.a; }
// tranh chieu: inf.z tan dan (0..1) co vien sang mau col2, inf.w bot phan che de thanh anh sang cong them
// vien lua om sat mot hinh trong anh Ch (kieu vienq cua boss), co lua cao theo col2.r
vec4 vienc(float t) {
  vec2 S = vec2(CHR, CHK) * 44.5217; vec2 lo = vec2(floor(inf.z / 4096.0), mod(inf.z, 4096.0)) * 2.0, hi = vec2(floor(inf.w / 4096.0), mod(inf.w, 4096.0)) * 2.0; vec2 p = uv * S;
  float g = (inf.y - 2.0) * 0.7854; vec2 D = vec2(cos(g), sin(g)), N = vec2(-D.y, D.x), h = vec2(dot(p, N), dot(p, D));
  float f = ns(h * vec2(0.050, 0.032) + vec2(t * 0.21, t * 1.5)), e = ns(h * 0.11 + vec2(-t * 0.5, t * 2.5)); p += N * (e - 0.5) * 9.0 + D * f * f * 30.0; float s = 0.0;
  for (int i = 0; i < 6; i++) { float z = float(i) * 1.047; vec2 q = p + vec2(cos(z), sin(z)) * 5.5; s += step(lo.x, q.x) * step(q.x, hi.x) * step(lo.y, q.y) * step(q.y, hi.y) * texture2D(Ch, q / S).a; }
  s *= 0.1667; return vec4(mix(col.rgb, col2, s * s * 0.8) * s * (0.55 + 0.75 * f) * col.a, 0.0); }
vec4 chieu(float t) { if (inf.y > 1.5) return vienc(t); vec4 a = texture2D(Ch, uv); if (inf.y > 0.5) { float d = (dot(uv, vec2(CHR, CHK)) * 44.5217 - inf.z) / 26.0; float k = exp(-d * d) + 0.45 * exp(-(d - 1.9) * (d - 1.9) * 9.0); return vec4((a.rgb * col.rgb + col2 * k * a.a * (0.35 + a.g + a.r)), a.a) * col.a; } vec3 c = a.rgb * col.rgb; float m = 1.0; if (inf.z > 0.002) { float d = fb(uv * vec2(CHR, CHK)) - inf.z * 1.12 + 0.10; m = smoothstep(0.0, 0.05, d); c += col2 * a.a * smoothstep(0.17, 0.0, d) * 1.2; } return vec4(c * m, a.a * (1.0 - inf.w) * m) * col.a; }
vec4 star() { vec2 p = uv; float r = length(p); if (inf.z > 0.5) { float q = max(0.0, 1.0 - r); q = q * q * (3.0 - 2.0 * q) * col.a; return vec4(col.rgb * q, inf.z > 1.5 ? q : 0.0); } float s = exp(-r * r * 9.0) * 0.8 + max(0.0, 1.0 - abs(p.x) * 14.0 - abs(p.y)) + max(0.0, 1.0 - abs(p.y) * 14.0 - abs(p.x)); return vec4(mix(col.rgb, vec3(1.0), clamp(s * 0.5, 0.0, 1.0)) * s * col.a, 0.0); }
vec4 trail(float t) { float q = uv.x, y = abs(uv.y * 2.0 - 1.0); float f = ns(vec2(q * 7.0 - t * 1.5, uv.y * 3.0)); float a = (1.0 - q) * (1.0 - q) * (exp(-y * y * 7.0) * 0.7 + smoothstep(0.55, 0.9, f) * (1.0 - y) * 0.7); return vec4(mix(col2, col.rgb, q) * a * col.a, 0.0); }
vec4 eye(float t) {
  vec2 p = uv; float r = length(p); if (r > 1.0) return vec4(0.0); float aa = smoothstep(1.0, 0.88, r); float a = atan(p.y, p.x);
  vec3 c = mix(col.rgb * 1.25, col.rgb * 0.45, smoothstep(0.35, 0.85, r)) * (0.85 + 0.3 * sin(a * 18.0) * smoothstep(0.4, 0.6, r));
  c = mix(c, vec3(0.03, 0.03, 0.05), smoothstep(0.80, 0.92, r)); vec2 pp = p - vec2(0.06, 0.0); float pr = length(pp * vec2(1.12, 1.0)); c = mix(vec3(0.01, 0.01, 0.02), c, smoothstep(0.46, 0.53, pr)); c += col.rgb * smoothstep(0.10, 0.0, abs(pr - 0.56)) * 0.6;
  c += smoothstep(0.24, 0.12, length(p - vec2(0.12, -0.33))) * 0.95; c += smoothstep(0.35, 0.0, length(p - vec2(-0.2, 0.36))) * 0.18;
  float lid = p.y + 0.40 - p.x * 0.52; c = mix(col2 * 0.55, c, smoothstep(0.0, 0.10, lid));
  return vec4(c * aa * col.a, aa * col.a);
}
vec4 water(float t) { // cột sáng và lưới sáng mặt nước, phủ lên cả bể
  vec2 p = uv; float x = p.x + p.y * 0.22; float s = 0.0;
  float k = 0.5 + 0.5 * sin(x * 11.0 + t * 0.21 + sin(x * 4.0 - t * 0.13) * 1.6), k2 = k * k, l = 0.5 + 0.5 * sin(x * 23.0 - t * 0.17 + sin(x * 7.0 + t * 0.1) * 2.0), l2 = l * l; s = k2 * k2 * k + l2 * l2 * l2 * 0.55;
  float z = max(0.0, 1.0 - p.y * 1.08), a = s * z * sqrt(z) * 0.26 * (0.55 + 0.9 * ns(vec2(x * 9.0 - t * 0.06, p.y * 7.0 - t * 0.10))); float asp = inf.w;
  if (p.y < 0.17) a += caus(vec2(p.x * 15.0, p.y * 26.0 * asp), t * 1.1) * smoothstep(0.17, 0.0, p.y) * 0.5;
  return vec4(col.rgb * a * col.a, 0.0);
}
vec4 floorl(float t) { vec2 p = uv; float persp = 1.0 / (0.35 + p.y); float c = caus(vec2((p.x - 0.5) * 16.0 * persp, persp * 9.0), t); float gr = ns(p * vec2(260.0, 60.0)); return vec4(col.rgb * (c * 0.55 * smoothstep(0.0, 0.25, p.y) + (gr - 0.5) * 0.10) * col.a, 0.0); }
vec4 rock(float t) {
  vec2 p = uv; float w = (fb(p * 2.2 + inf.z) - 0.5) * 0.42; float r = length(p) + w; if (r > 1.0 || p.y > 0.55) return vec4(0.0);
  float z = sqrt(max(0.0, 1.0 - r * r)); vec3 n = normalize(vec3(p.x + (ns(p * 5.0 + inf.z) - 0.5) * 0.8, p.y + (ns(p * 5.0 + inf.z + 9.0) - 0.5) * 0.8, z + 0.25)); float d = clamp(dot(n, normalize(vec3(-0.3, -0.8, 0.5))), 0.0, 1.0);
  vec3 c = mix(col.rgb, col.rgb * 1.5, ns(p * 9.0 + inf.z)) * (0.35 + 0.95 * d); float ms = smoothstep(0.45, 0.75, d + (ns(p * 7.0) - 0.5) * 0.5); c = mix(c, col2 * (0.4 + 0.8 * d), ms * 0.75); c += caus(pos * 0.03, t) * d * 0.22;
  float a = smoothstep(1.0, 0.95, r) * smoothstep(0.55, 0.45, p.y) * col.a; return vec4(c * a, a);
}
vec4 slash(float q) { vec2 p = uv; float r = length(p); float a = atan(p.y, p.x); float hd = -2.5 + 5.6 * (1.0 - pow(1.0 - q, 3.0)); float tail = clamp((hd - a) / 3.4, 0.0, 1.0); float on = step(a, hd) * (1.0 - tail); float w = 0.30 * sin(clamp((a + 2.5) / 5.0, 0.0, 1.0) * 3.1416) + 0.01; float d = (0.90 - r) / w; float m = step(0.0, d) * step(d, 1.0) * (1.0 - d); float e = smoothstep(0.05, 0.0, abs(r - 0.88)); float fd = 1.0 - smoothstep(0.55, 1.0, q); vec3 c = mix(col.rgb, col2, clamp(m * m + e, 0.0, 1.0)); return vec4(c * (m * 1.1 + e * 1.3) * on * fd * col.a * 1.5, 0.0); }
vec4 flame(float t) { // gốc ở v = 1, ngọn ở v = -1
  float y = (1.0 - uv.y) * 0.5; float n = fb(vec2(uv.x * 1.5 + inf.z * 3.1, y * 2.2 - t * 2.6 + inf.z)); float n2 = ns(vec2(uv.x * 3.5 + inf.z, y * 5.0 - t * 4.2)); float x = uv.x + (n - 0.5) * 1.1 * y; float w = (1.0 - y) * (0.62 + 0.3 * n2) * smoothstep(0.0, 0.12, y + 0.05); float b = clamp((w - abs(x)) / 0.42, 0.0, 1.0); b *= smoothstep(1.0, 0.65, y + (n - 0.5) * 0.7);
  vec3 c = mix(col.rgb * 0.7, col.rgb, smoothstep(0.0, 0.35, b)); c = mix(c, col2, smoothstep(0.55, 1.0, b) * 0.85); return vec4(c * b * 0.95 * col.a, b * 0.5 * col.a); }
vec4 wavek(float t) { // sóng cuộn dâng từ trái sang phải
  float y = (1.0 - uv.y) * 0.5, x = uv.x; float crest = 0.80 + 0.12 * sin(x * 4.0 + t * 3.0) - 0.55 * max(0.0, -x) - pow(max(0.0, x), 3.0) * 0.9; float d = crest - y; float in1 = smoothstep(0.0, 0.03, d); float st = 0.5 + 0.5 * sin(d * 34.0 - t * 7.0 + x * 5.0 + fb(vec2(x * 3.0, y * 3.0)) * 6.0); float foam = smoothstep(0.16, 0.0, d + (ns(vec2(x * 9.0 + t * 3.0, y * 9.0)) - 0.5) * 0.12) * in1; float a = in1 * smoothstep(-1.0, -0.4, x) * smoothstep(0.0, 0.15, y + 0.05) * col.a;
  vec3 c = mix(col.rgb * 0.55, col.rgb * 1.15, st * 0.6 + y * 0.5); c = mix(c, col2, clamp(foam + pow(st, 6.0) * 0.4, 0.0, 1.0)); return vec4(c * a * 0.9, a * 0.62); }
vec4 bolt() { float x = uv.x, sd = inf.z; float e = 1.0 - abs(x); float o = (ns(vec2(x * 3.0 + sd * 7.0, sd)) - 0.5) * 1.3 + (ns(vec2(x * 9.0 + sd * 3.0, sd + 4.0)) - 0.5) * 0.6; o *= smoothstep(0.0, 0.25, e); float d = abs(uv.y - o); float o2 = o + (ns(vec2(x * 6.0 + sd, sd + 9.0)) - 0.5) * 1.1 * smoothstep(-0.4, 0.6, x); float d2 = abs(uv.y - o2); float g = exp(-d * 9.0) * 0.8 + smoothstep(0.07, 0.01, d) * 1.4 + exp(-d2 * 16.0) * 0.4 + smoothstep(0.04, 0.0, d2) * 0.7; g *= smoothstep(1.0, 0.7, abs(uv.y)); return vec4(mix(col.rgb, vec3(1.0), clamp(g * 0.6 - 0.15, 0.0, 1.0)) * g * inf.w, 0.0); }
// vien o vuong chay lua: uv tinh bang don vi bo cuc tu tam o, inf.zw nua canh, inf.y 1 lua, 2 them set
vec4 vieno(float t) {
  vec2 b = inf.zw, p = uv; float d0 = sdb(p, b, 9.0); if (d0 < -9.0 && p.y < b.y - 27.0) return vec4(0.0); float e = ns(p * 0.13 + vec2(-t * 0.6, t * 2.2)), f = ns(p * vec2(0.085, 0.055) + vec2(t * 0.25, t * 1.35)); float d = sdb(p + vec2((e - 0.5) * 7.0, f * f * 19.0), b, 9.0);
  float l = d > 0.0 ? max(0.0, 1.0 - d * 0.13) : max(0.0, 1.0 + d * 0.16); l *= l * (0.45 + 0.95 * f); float a = atan(p.y / b.y, p.x / b.x) * 0.15915; float w = fract(a - t * 0.30), w2 = fract(a - t * 0.30 + 0.5); w = pow(w, 7.0) * smoothstep(1.0, 0.96, w) + pow(w2, 7.0) * smoothstep(1.0, 0.96, w2); float g = exp(-abs(d0 + 0.6) * 0.85);
  vec3 c = mix(col.rgb, col2, clamp(l * l * 0.9, 0.0, 1.0)) * l * 1.15 + mix(col.rgb, vec3(1.0), 0.35 + 0.6 * w) * g * (0.30 + 1.7 * w);
  if (inf.y > 1.5) { float k = floor(t * 9.0); float n = ns(vec2(a * 46.0 + k * 3.7, k * 1.3)) + 0.5 * ns(vec2(a * 130.0, k * 2.1)) - 0.75; float q = abs(d0 - 1.0 - n * 9.0); c += mix(col2, vec3(1.0), 0.6) * (smoothstep(1.3, 0.0, q) + 0.30 * exp(-q * 0.5)) * step(0.45, h1(vec2(k, floor(a * 4.0)))) * 0.9; }
  return vec4(c * col.a, 0.0); }
vec4 ringk() { if (inf.y > 0.5) return vieno(_Time.x); float r = length(uv), q = inf.z; if (r > 1.0) return vec4(0.0); float R = 0.95 * (1.0 - pow(1.0 - q, 2.6)); float w = 0.22 * (1.0 - q) + 0.015; float m = smoothstep(w, 0.0, abs(r - R)) ; float in1 = smoothstep(R, R - 0.5, r) * 0.0 + step(r, R) * pow(r / max(R, 0.01), 4.0) * 0.35; return vec4(mix(col.rgb, vec3(1.0), m * m * 0.7) * (m + in1) * (1.0 - q) * smoothstep(1.0, 0.93, r) * col.a * 1.3, 0.0); }
vec4 shieldk(float t) { float r = length(uv); if (r > 1.0) return vec4(0.0); float z = sqrt(1.0 - r * r); vec2 p = uv / (0.55 + z * 0.6) * 5.0; vec2 s = vec2(1.0, 1.732); vec2 a = mod(p, s) - s * 0.5, b = mod(p - s * 0.5, s) - s * 0.5; vec2 h = dot(a, a) < dot(b, b) ? a : b; vec2 ah = abs(h); float hx = max(ah.x, dot(ah, vec2(0.5, 0.866))); float ln1 = smoothstep(0.42, 0.5, hx); vec2 id = p - h; float tw = 0.5 + 0.5 * sin(t * 2.2 + h1(id) * 30.0); float fr = pow(1.0 - z, 2.0); float sw = smoothstep(0.16, 0.0, abs(fract(t * 0.35) * 3.0 - 1.5 - uv.y)); float v = fr * 0.85 + ln1 * (0.16 + 0.3 * fr + 0.5 * sw) + tw * tw * 0.07 + smoothstep(0.35, 0.0, length(uv - vec2(-0.35, -0.5))) * 0.25; return vec4(mix(col.rgb, vec3(1.0), fr * 0.4) * v * smoothstep(1.0, 0.96, r) * inf.w, 0.0); }
vec4 cloud(float t) { vec2 p = uv; float n = fb(p * vec2(1.7, 1.3) + vec2(inf.w + t * 0.12, inf.w * 1.7 - t * 0.05)); float n2 = fb(p * 3.6 + vec2(inf.w - t * 0.2, t * 0.09)); float d = 1.0 - length(p * vec2(1.0, 1.05)) + (n - 0.5) * 1.1; float a = smoothstep(0.12, 0.55, d) * smoothstep(1.0, 0.8, length(p)); float sh = clamp(0.35 + (n2 - 0.4) * 1.6 - p.y * 0.35, 0.0, 1.0); vec3 c = col.rgb * (0.55 + 1.1 * sh); c += col2 * inf.z * (smoothstep(0.35, 0.85, n2 + p.y * 0.35) * 0.9 + pow(ns(p * 2.0 + t * 1.5 + inf.w), 5.0) * 1.6 * inf.z); a *= col.a; return vec4(c * a, a); }
vec4 vortex(float t) { float r = length(uv); if (r > 1.0) return vec4(0.0); float a = atan(uv.y, uv.x); float s = 0.5 + 0.5 * sin(a * 3.0 + log(r + 0.03) * 6.0 + t * 2.2); float s2 = 0.5 + 0.5 * sin(a * 5.0 + log(r + 0.03) * 9.0 + t * 3.4); float n = fb(vec2(a * 2.0 + sin(a), r * 5.0 - t)); float g = (pow(s, 3.0) * 0.7 + pow(s2, 5.0) * 0.45) * (0.5 + n) * smoothstep(1.0, 0.45, r); float core = exp(-r * r * 22.0) * 1.3; return vec4((mix(col.rgb, col2, clamp(core + g * 0.35, 0.0, 1.0)) * (g + core)) * col.a * inf.z, 0.0); }
vec4 pillar(float t) { float x = uv.x, y = uv.y; float c = exp(-x * x * 26.0) * 1.0 + exp(-x * x * 5.0) * 0.5; float st = pow(ns(vec2(x * 9.0, y * 3.0 + t * 3.2)), 3.0) * 1.3 + pow(ns(vec2(x * 22.0, y * 6.0 + t * 5.5)), 6.0) * 1.8; float e = smoothstep(1.0, 0.55, abs(x)); float v = (c + st * 0.8 * exp(-x * x * 3.0)) * e * smoothstep(1.0, 0.86, y); return vec4(mix(col.rgb, col2, clamp(exp(-x * x * 30.0) + st * 0.3, 0.0, 1.0)) * v * col.a, 0.0); }
vec4 egg(float t) { vec2 p = uv * 1.12; p.x /= 1.0 + p.y * 0.20; p.x *= 1.22; float r = length(p); if (r > 1.04) return vec4(0.0); float a = smoothstep(1.02, 0.985, r); float z = sqrt(max(0.0, 1.0 - r * r)); vec3 n = normalize(vec3(p, z + 0.02)); vec3 L = normalize(vec3(-0.4, -0.7, 0.65)); float d = clamp(dot(n, L), 0.0, 1.0);
  float sp = smoothstep(0.60, 0.66, fb(p * vec2(3.2, 2.6) + inf.w)); vec3 c = mix(col.rgb, col.rgb * 0.62 + col2 * 0.12, sp); c *= 0.42 + 0.72 * d; vec3 H = normalize(L + vec3(0.0, 0.0, 1.0)); c += pow(clamp(dot(n, H), 0.0, 1.0), 40.0) * 0.6 + pow(1.0 - z, 3.0) * col2 * 0.55;
  c = mix(c, c * (0.7 + 0.6 * rain(p.y * 0.6 + p.x * 0.4 + t * 0.05)), 0.16);
  float q = inf.z; vec2 w = p + (vec2(ns(p * 3.0 + inf.w), ns(p * 3.0 + inf.w + 9.0)) - 0.5) * 0.5; float e1 = abs(ns(w * 2.6 + inf.w) - 0.5), e2 = abs(ns(w * 4.7 + inf.w + 3.0) - 0.5); float reach = smoothstep(q * 1.6 + 0.02, q * 1.6 - 0.35, length(p - vec2(0.12, -0.25))) * step(0.02, q); float cw = 0.010 + 0.030 * q; float ck = max(smoothstep(cw, cw * 0.3, e1), smoothstep(cw * 0.8, cw * 0.2, e2) * smoothstep(0.35, 0.7, q)) * reach; float gw = (smoothstep(0.16, 0.0, e1) * 0.5 + smoothstep(0.10, 0.0, e2) * 0.3) * reach * q;
  c = mix(c, mix(col2, vec3(1.0), 0.55) * 1.3, ck); c += col2 * (gw + q * q * 0.25 * (0.7 + 0.3 * sin(t * 9.0))); return vec4(c * a * col.a, a * col.a); }
vec3 nh(vec3 t, float g) { return g < 0.5 ? t * 2.0 * g : mix(t, vec3(1.0), 2.0 * g - 1.0); }
vec4 giao(float t) { // tranh nhân dạng: màu tóc ở col, màu vây ở col2; phần tư dưới của ảnh là mặt nạ (đỏ: tóc, lục: vây và dải lụa, lam: chỗ phát sáng)
  vec4 a = texture2D(Ng, uv); vec3 m = texture2D(Ng, vec2(uv.x, 0.75 + uv.y / 3.0)).rgb; vec3 c = a.rgb / max(a.a, 0.004); float g = dot(c, vec3(0.3333));
  vec3 o = c * (1.0 - clamp(m.r + m.g, 0.0, 1.0)) + nh(col.rgb, g) * m.r + nh(col2, g) * m.g; o += o * m.b * (0.35 + 0.35 * sin(t * 2.2));
  vec2 q = pos * 0.02; float k = 0.0; for (int i = 0; i < 2; i++) { float z = float(i); q += vec2(sin(q.y * 1.3 + t * 0.7 + z), cos(q.x * 1.2 - t * 0.6 + z * 1.7)) * 0.8; k += abs(sin(q.x) * cos(q.y)); } k = max(0.0, 1.0 - k); o += o * (1.0 - o) * k * k * 0.42;
  o = mix(o, vec3(1.0), inf.w) * inf.z; return vec4(o * a.a, a.a) * col.a;
}
// khung giao diện: uv là điểm ảnh tính từ tâm, inf.zw là nửa rộng nửa cao, inf.y là kiểu (xem da.rs), Sc là số điểm ảnh trên một đơn vị
vec4 hop(float t) {
  float st = inf.y; vec2 b = inf.zw; float y = clamp(uv.y / b.y * 0.5 + 0.5, 0.0, 1.0); float r = min((st < 0.5 ? 11.0 : st < 1.5 ? 10.0 : st < 2.5 ? 17.0 : st < 5.5 ? 999.0 : 9.0) * Sc, min(b.x, b.y));
  if (st > 8.5) { // khung cảnh: ngoài góc bo là màu nền bảng, viền vàng, trong chỉ có bóng ở mép
    float q = sdb(uv, b, 12.0 * Sc), k = -q / Sc, v = 1.0 - smoothstep(1.2, 2.0, k); vec3 au = mix(vec3(1.0, 0.86, 0.52), vec3(0.62, 0.42, 0.18), y); return vec4(mix(au, mix(col.rgb, col2, y), clamp(0.5 + q, 0.0, 1.0)) * v, max(v, (1.0 - smoothstep(2.0, 9.0, k)) * 0.36)); }
  if (st > 7.5) { // gạch trang trí: mờ dần hai đầu, viên thoi ở giữa
    vec2 p = uv / Sc; float x = abs(uv.x) / b.x; float l = smoothstep(0.9, 0.3, abs(p.y)) * (1.0 - x) * smoothstep(6.0, 8.0, abs(p.x)); float d = abs(p.x) + abs(p.y); l += smoothstep(4.2, 3.4, d) * (0.75 + 0.5 * step(p.y + p.x, 0.0)); return vec4(col.rgb, 1.0) * clamp(l, 0.0, 1.0) * col.a; }
  float d = sdb(uv, b, r), a = clamp(0.5 - d, 0.0, 1.0), e = -d / Sc; vec3 c = mix(col.rgb, col2, y);
  if (st < 0.5) { c *= 1.0 + 0.14 * smoothstep(0.4, 0.0, y); c = mix(c, c * 1.75 + 0.05, (1.0 - smoothstep(0.7, 1.5, e)) * 0.6); }
  else if (st < 1.5) { c += (1.0 - smoothstep(0.44, 0.52, y)) * 0.055; c += (smoothstep(0.9, 1.5, e) - smoothstep(1.7, 2.6, e)) * (1.0 - y) * 0.30; c *= 1.0 - (1.0 - smoothstep(1.0, 4.0, e)) * y * 0.34; c = mix(c, col2 * 0.25, 1.0 - smoothstep(0.5, 1.2, e)); }
  else if (st < 2.5) {
    vec2 g = uv / Sc / vec2(30.0, 15.0); vec2 f = vec2(fract(g.x + 0.5 * mod(floor(g.y), 2.0)) - 0.5, fract(g.y)); float q = length(vec2(f.x, (1.0 - f.y) * 0.5)); c += (q < 0.5 ? smoothstep(0.16, 0.0, abs(fract(q * 6.0 + 0.5) - 0.5)) : 0.0) * 0.020 * (1.2 - y);
    c += exp(-dot(vec2(uv.x / b.x, y * 3.0), vec2(uv.x / b.x, y * 3.0)) * 1.6) * vec3(0.05, 0.10, 0.11);
    vec2 k = (b - abs(uv)) / Sc; float m = max(k.x, k.y); float w = m < 30.0 ? 3.4 : m < 34.0 ? 4.6 : 1.8; float an = 0.5 + 0.5 * sin((uv.x * 0.8 + uv.y) / Sc * 0.032 + 0.6); vec3 au = mix(vec3(0.55, 0.37, 0.14), vec3(1.0, 0.88, 0.56), an);
    c = mix(c, au * 0.62, (smoothstep(5.0, 5.4, e) - smoothstep(6.0, 6.4, e)) * 0.7); c *= 1.0 - (1.0 - smoothstep(w, w + 2.2, e)) * 0.6; float au1 = 1.0 - smoothstep(w - 0.3, w + 0.3, e); c = mix(c, au * (0.72 + 0.5 * smoothstep(w * 0.8, w * 0.35, abs(e - w * 0.4) * 2.0)), au1); }
  else if (st < 3.5) { c = mix(c, c * 1.6 + 0.04, 1.0 - smoothstep(0.7, 1.4, e)); }
  else if (st < 4.5) { c *= 0.55 + 0.45 * smoothstep(0.0, 3.0, e + y * 2.0); }
  else if (st < 5.5) { c += smoothstep(0.42, 0.30, abs(y - 0.30)) * 0.16; c *= 1.0 - smoothstep(0.75, 1.0, y) * 0.25; }
  else { float w = st < 6.5 ? 1.5 : 2.2; vec3 au = st < 6.5 ? mix(vec3(1.0, 0.86, 0.52), vec3(0.66, 0.44, 0.18), y) : col.rgb; vec3 n = st < 6.5 ? c : mix(vec3(0.05, 0.10, 0.12), col2 * 0.34 + 0.03, y * y); n *= st < 6.5 ? 1.0 : 0.6 + 0.4 * smoothstep(0.0, 9.0, e - w); c = mix(au * (1.25 - 0.5 * y), n, smoothstep(w - 0.4, w + 0.4, e)); }
  float bg = st < 3.5 || st > 5.5 ? (1.0 - smoothstep(0.0, 5.0 * Sc, sdb(uv - vec2(0.0, 1.6 * Sc), b, r))) * 0.40 * (1.0 - a) : 0.0; return vec4(c * a, a + bg) * col.a;
}
vec3 mo(float p) { p = floor(p + 0.5); float r = floor(p / 65536.0); p -= r * 65536.0; float g = floor(p / 256.0); return vec3(r, g, p - g * 256.0) / 255.0; }
// cá bằng tranh: Ca có R thân, G vây, B trung tính. col.rgb màu thân ở đỉnh, col.a là v (0 lưng, 1 bụng), col2 màu hoa văn, inf.z inf.w màu gốc vây, ngọn vây
// inf.y gói: hoa văn 3 bit, phẩm 3 bit, độ đậm 4 bit, x của mũi 4 bit, dài thân 5 bit (mỗi nấc 16 điểm ảnh)
float hoav(float pat, float u, float v, float cv, float seed, float t) {
  vec2 sp = vec2(u * 5.0 + seed * 3.7, cv * 1.5 + seed); float m = 0.0;
  if (pat < 1.5) { vec2 g = vec2(u * 9.0, cv * 3.2); vec2 id = floor(g); vec2 o = vec2(h1(id + seed), h1(id + seed + 9.0)) * 0.5 + 0.25; float d = length(fract(g) - o); m = smoothstep(0.30, 0.20, d) * step(0.35, h1(id + seed + 4.0)) * smoothstep(0.75, 0.2, v); }
  else if (pat < 2.5) { float w = (ns(vec2(cv * 3.0, seed)) - 0.5) * 0.05; for (int i = 0; i < 3; i++) { float c = 0.24 + float(i) * 0.25 + w; m = max(m, smoothstep(0.058, 0.040, abs(u - c - v * v * 0.02))); } }
  else if (pat < 3.5) { float w = u * 34.0 + (fb(sp * 1.3) - 0.5) * 11.0; m = smoothstep(0.30, 0.66, sin(w)) * smoothstep(0.75, -0.1, v) * smoothstep(0.05, 0.2, u) * smoothstep(0.95, 0.8, u); }
  else if (pat < 4.5) { float f = fb(sp * vec2(0.9, 1.0)) - v * 0.13; m = smoothstep(0.49, 0.55, f); }
  else if (pat < 5.5) { m = smoothstep(0.18, 0.10, abs(cv + 0.12 + sin(u * 9.0) * 0.03)) * smoothstep(0.04, 0.16, u) * smoothstep(0.98, 0.9, u); }
  else if (pat < 6.5) { float f = fb(vec2(u * 7.0 + t * 0.16, cv * 2.0 - t * 0.1 + seed)); m = smoothstep(0.35, 0.75, f - v * 0.35); }
  else { vec2 g = vec2(u * 11.0, cv * 4.0); vec2 id = floor(g); vec2 f = fract(g) - 0.5; float tw = 0.5 + 0.5 * sin(t * 2.5 + h1(id + seed) * 40.0); float s = max(0.0, 1.0 - length(f) * 3.2) + max(0.0, 0.12 - abs(f.x) * abs(f.y) * 22.0) * step(length(f), 0.42); m = clamp(s * tw * 1.7, 0.0, 1.0) * step(0.5, h1(id + seed + 2.0)); }
  return m;
}
// thien y: chat lieu m phu len than va vay. b mau than, k mau hoa van, l do sang cua tranh, u 0 duoi 1 mui, cv -1 lung 1 bung; w la phan alpha giu lai
float vet(vec2 p, float w) { return smoothstep(w, 0.0, abs(ns(p) - 0.5)); }
float hoan(vec2 q, float sd) { vec2 id = floor(q); vec2 f = fract(q) - 0.5 + (vec2(h1(id + sd), h1(id + sd + 3.0)) - 0.5) * 0.35; float a = atan(f.y, f.x) + h1(id + 7.0) * 6.0; return smoothstep(0.03, -0.02, length(f) - 0.30 * (0.62 + 0.38 * cos(5.0 * a))) * step(0.42, h1(id + sd + 11.0)); }
vec4 yk(float m, vec3 b, vec3 k, float l, float u, float cv, float t) {
  vec2 p = vec2(u * 6.0, cv * 2.0); vec3 c = b * (0.50 + 0.95 * l); float w = 1.0;
  if (m < 1.5) { float q = l * 1.15 + 0.10 * sin(cv * 7.0 + u * 5.0); c = b * (0.30 + 0.85 * smoothstep(0.15, 0.85, q)) + k * smoothstep(0.62, 0.80, q) * 0.45; c += k * smoothstep(0.05, 0.0, abs(fract(u * 0.6 + cv * 0.10 - t * 0.16) - 0.5)) * 0.7; }
  else if (m < 2.5) { float e = vet(p * 1.7, 0.045) + vet(p * 3.4 + 5.0, 0.03) * 0.6; c = b * (0.50 + 0.75 * l) + k * (e * 0.55 + pow(l, 4.0) * 0.55); w = 0.86; }
  else if (m < 3.5) { float n = fb(p * 1.5 + vec2(0.0, t * 0.05)); float e = smoothstep(0.085, 0.0, abs(n - 0.48)); c = b * (0.35 + 0.8 * l) + mix(vec3(1.0, 0.20, 0.02), k, e) * e * (1.05 + 0.35 * sin(t * 2.2 + n * 25.0)) + vec3(0.5, 0.08, 0.0) * smoothstep(0.22, 0.0, abs(n - 0.48)) * 0.6; }
  else if (m < 4.5) { float n = fb(p * 1.1 + vec2(t * 0.05, 0.0)); float n2 = fb(p * 2.0 + 4.0 - vec2(0.0, t * 0.04)); c = mix(b * 0.55, k, smoothstep(0.42, 0.78, n) * 0.75); c = mix(c, vec3(0.95, 0.35, 0.85), smoothstep(0.50, 0.80, n2) * 0.45); c *= 0.45 + 0.75 * l; vec2 g = vec2(u * 24.0, cv * 8.0); vec2 id = floor(g); float s = smoothstep(0.24, 0.0, length(fract(g) - 0.5 + (vec2(h1(id), h1(id + 2.0)) - 0.5) * 0.5)) * step(0.62, h1(id + 9.0)); c += s * (0.55 + 0.9 * pow(0.5 + 0.5 * sin(t * 2.4 + h1(id) * 50.0), 3.0)); }
  else if (m < 5.5) { float n = fb(p * 0.8 + fb(p * 1.3) * 1.4); c = b * (0.62 + 0.50 * l) + b * (1.0 - l) * 0.18; c = mix(c, c * 1.25 + k * 0.12, smoothstep(0.42, 0.66, n)); c += k * pow(l, 7.0) * 0.75; }
  else if (m < 6.5) { float n = ns(vec2(u * 5.0 - t * 0.7, cv * 2.2 + sin(t * 0.8 + u * 4.0))); c = b * (0.40 + 0.7 * l) + k * (pow(1.0 - l, 2.0) * 0.55 + smoothstep(0.55, 0.9, n) * 0.55); w = 0.42 + 0.34 * n; }
  else if (m < 7.5) { float e = abs(ns(vec2(u * 7.0 + t * 1.4, cv * 3.0 - t * 0.7)) - 0.5); float g = step(0.30, ns(vec2(t * 3.0, u * 2.0))); c = b * (0.40 + 0.85 * l) + k * (smoothstep(0.035, 0.0, e) * 1.5 * g + smoothstep(0.17, 0.0, e) * 0.35); }
  else if (m < 8.5) { float n = fb(p * 1.3 + 3.0) + cv * 0.20; c = mix(b * (0.5 + 0.8 * l), vec3(0.95, 0.93, 0.87) * (0.55 + 0.55 * l), smoothstep(0.40, 0.62, n)); c = mix(c, b * 0.6, vet(p * vec2(0.7, 2.2), 0.05) * 0.5); }
  else if (m < 9.5) { vec2 g = vec2(u * 20.0, cv * 6.5); g.x += 0.5 * mod(floor(g.y), 2.0); vec2 f = fract(g) - vec2(0.5, 0.85); float d = length(f * vec2(1.0, 0.9)); float e = smoothstep(0.10, 0.0, abs(d - 0.52)); c = b * (0.42 + 0.95 * l) * (1.05 - 0.5 * smoothstep(0.25, 0.75, d)); c += k * e * (0.30 + 0.6 * l) + k * smoothstep(0.05, 0.0, abs(fract(u * 0.55 + cv * 0.14 - t * 0.14) - 0.5)) * 0.55; }
  else if (m < 10.5) { float e = max(hoan(p * 1.15, 1.0), hoan(p * 1.9 + 4.0, 5.0)); c = mix(b * (0.60 + 0.60 * l), k * (0.72 + 0.40 * l), e * 0.9); }
  else if (m < 11.5) { vec2 q = p * 0.7 + vec2(fb(p * 0.9 + t * 0.12), fb(p * 0.9 + 9.0 - t * 0.10)) * 2.4; float n = fb(q); c = mix(b, rain(n * 1.7 + t * 0.07), 0.78) * (0.28 + 1.05 * l); c += k * vet(q * 1.4, 0.05) * 0.55; }
  else if (m < 12.5) { vec2 s = vec2(1.0, 1.732); vec2 q = p * 1.15 + (vec2(ns(p * 2.0), ns(p * 2.0 + 8.0)) - 0.5) * 0.5; vec2 a = mod(q, s) - s * 0.5, e = mod(q - s * 0.5, s) - s * 0.5; vec2 h = dot(a, a) < dot(e, e) ? a : e; vec2 ah = abs(h); float x = max(ah.x, dot(ah, vec2(0.5, 0.866))); vec2 id = q - h; c = mix(b, rain(h1(floor(id * 4.0 + 0.5)) + 0.05 * sin(t + id.x)), 0.62) * (0.45 + 0.95 * l); c += k * pow(l, 5.0) * 0.6; c *= 1.0 - 0.75 * smoothstep(0.42, 0.49, x); w = 0.93; }
  else if (m < 13.5) { float n = fb(p * 1.5); float e = smoothstep(0.055, 0.0, abs(n - 0.5)) + smoothstep(0.04, 0.0, abs(fb(p * 2.6 + 3.0) - 0.5)) * 0.5; c = b * (0.50 + 0.90 * l) + k * e * (0.45 + 0.40 * sin(t * 2.6 - u * 7.0)); }
  else if (m < 14.5) { float q = smoothstep(0.42, 0.58, u + (ns(p * 1.4) - 0.5) * 0.30); float n = fb(p * 1.5 + vec2(0.0, t * 0.05)); float e = smoothstep(0.085, 0.0, abs(n - 0.48)); vec3 h = vec3(0.30, 0.07, 0.04) * (0.6 + l) + mix(vec3(1.0, 0.22, 0.02), k, e) * e * 1.2; vec3 i = b * (0.55 + 0.75 * l) + vec3(1.0) * (vet(p * 1.7, 0.045) * 0.5 + pow(l, 4.0) * 0.5); c = mix(i, h, q); c += vec3(1.0, 0.9, 0.8) * smoothstep(0.10, 0.0, abs(q - 0.5)) * 0.5; }
  else if (m < 15.5) { float q = smoothstep(-0.10, 0.10, cv * 0.9 + 0.34 * sin(u * 6.2832 + 0.6) + (fb(p + t * 0.06) - 0.5) * 0.35); vec3 am = vec3(0.07, 0.07, 0.10) * (0.7 + 1.6 * l), du = vec3(0.96, 0.96, 0.93) * (0.50 + 0.62 * l); c = mix(am, du, q); c += k * smoothstep(0.35, 0.0, abs(q - 0.5)) * 0.18; }
  else if (m < 16.5) { float x = sin(u * 8.0 + fb(vec2(u * 3.0, t * 0.25)) * 7.0 + t * 0.7); float g = pow(0.5 + 0.5 * x, 3.0) * smoothstep(1.1, -0.7, cv); c = b * (0.45 + 0.9 * l) + mix(vec3(0.10, 1.0, 0.62), k, 0.5 + 0.5 * sin(u * 5.0 + t * 0.5)) * g * (0.55 + 0.5 * l); }
  else if (m < 17.5) { float e = max(hoan(p * 1.05, 2.0), vet(p * vec2(0.8, 1.8) + 3.0, 0.035)); e = max(e, smoothstep(0.03, 0.0, abs(abs(cv) - 0.78)) * 0.9); c = b * (0.62 + 0.45 * l) + vec3(pow(l, 6.0) * 0.45); c = mix(c, k * (0.55 + 0.65 * l), e * 0.88); }
  else if (m < 18.5) { float x = sin((cv * 2.6 + fb(vec2(u * 1.6, cv * 3.4)) * 2.6) * 7.0); c = mix(b, k, 0.35 + 0.30 * x) * (0.52 + 0.90 * l) + vec3(pow(l, 8.0) * 0.18); }
  else if (m < 19.5) { float n = fb(vec2(u * 5.0 + t * 0.9, cv * 2.6 + sin(u * 6.0 + t) * 0.2)); c = mix(b, k, smoothstep(0.38, 0.74, n)) * (0.52 + 0.85 * l) + vec3(1.0, 0.75, 0.30) * pow(n, 4.0) * 0.9; }
  else if (m < 20.5) { float x = sin(cv * 8.0 + sin(u * 9.0 + t * 1.1) * 1.5 - t * 1.3 + u * 4.0); c = b * (0.48 + 0.85 * l); c = mix(c, k, smoothstep(0.72, 1.0, x) * 0.62); c += k * pow(l, 6.0) * 0.35; }
  else if (m < 21.5) { c = mix(b, vec3(1.0), 0.35 * l) * (0.66 + 0.55 * l) + k * smoothstep(0.07, 0.0, abs(fract(u * 0.5 - cv * 0.12 - t * 0.20) - 0.5)) * 0.8; c += vec3(1.0, 0.80, 0.42) * pow(1.0 - l, 3.0) * 0.45; }
  else if (m < 22.5) { c = b * (0.55 + 0.80 * l) + k * smoothstep(0.80, 1.0, sin(u * 26.0 + cv * 3.0)) * 0.10; c = mix(c, k * (0.6 + 0.5 * l), smoothstep(0.035, 0.015, abs(abs(cv) - 0.62)) * step(0.4, fract(u * 18.0)) * 0.8); }
  else if (m < 23.5) { vec2 g = vec2(u * 5.0, cv * 1.5 + t * 0.10); g.y += 0.37 * floor(g.x); float h = h1(floor(g)); g = fract(g) - 0.5; g.x += 0.10 * sin(t * 0.8 + h * 9.0); float r = length(g * vec2(1.05 + 0.12 * sin(t * 2.4 + h * 20.0), 1.0)); r = smoothstep(0.24, 0.20, r) * step(g.y, 0.02) * (0.45 + 2.0 * r) + step(0.02, g.y) * smoothstep(0.40, 0.02, g.y) * step(abs(g.x), 0.17) * smoothstep(0.30, 0.0, abs(fract(g.x * 9.0 + 0.25 * sin(g.y * 16.0 - t * 2.5)) - 0.5)); c = b * (0.40 + 0.9 * l) + mix(k, vec3(0.35, 0.90, 1.0), step(0.5, h)) * r * 1.15; }
  else if (m < 24.5) { vec2 q = vec2(p.x * 1.1 + p.y * 0.7, p.y * 1.6 - p.x * 0.35) + (ns(p) - 0.5) * 0.9; float h = h1(floor(q) + step(1.0, fract(q.x) + fract(q.y)) * 0.37); q = fract(q); float e = min(min(min(q.x, q.y), 1.0 - max(q.x, q.y)), abs(q.x + q.y - 1.0) * 0.7); c = mix(b, rain(h + t * 0.06 + u * 0.3), 0.30) * (0.38 + 0.95 * l) + 0.45 * smoothstep(0.88, 1.0, fract(h * 7.0 + t * 0.35)); c = mix(c, k * 1.15, smoothstep(0.055, 0.01, e)); }
  else if (m < 25.5) { float n = fb(vec2(u * 2.2 - t * 0.10, cv * 0.9 + 3.0)); float x = sin(cv * 4.0 + n * 9.0 + u * 2.0); c = b * (0.45 + 0.9 * l) + k * smoothstep(0.35, 0.75, x) * smoothstep(0.22, 0.52, ns(vec2(u * 4.0, cv * 34.0 + n * 20.0)) + x * 0.25) * (0.60 + 0.80 * l); }
  else { vec2 g = vec2(u * 8.0, cv * 3.2 + 8.0); float s = mod(floor(g.y), 2.0) * 2.0 - 1.0; g.x = g.x * s + t * 0.7 + floor(g.y) * 0.37; float h = h1(floor(g)); g = fract(g) - 0.5; g.y += 0.10 * sin(t * 2.0 + h * 9.0); float e = smoothstep(0.30, 0.22, length(g * vec2(1.0, 2.3))) + step(g.x, -0.22) * step(-0.44, g.x) * step(abs(g.y), (-0.20 - g.x) * 0.8); c = b * (0.45 + 0.85 * l); c = mix(c, mix(mix(k, vec3(1.0, 0.35, 0.14), step(0.45, h)), vec3(1.0), step(0.78, h)) * (0.65 + 0.55 * l), min(e, 1.0) * 0.92); }
  return vec4(c, w);
}
vec4 ca(float t) {
  vec4 a = texture2D(Ca, uv); if (a.a < 0.008) return vec4(0.0);
  float n = floor(inf.y + 0.5); float xl = floor(n / 16384.0); n -= xl * 16384.0; float x0 = floor(n / 1024.0); n -= x0 * 1024.0; float ap = floor(n / 64.0); n -= ap * 64.0; float rk = floor(n / 8.0), pat = n - rk * 8.0; // thiên y: n là mã chất liệu
  float u = 1.0 - (fract(uv.x * 8.0) * 32.0 - x0) / xl, v = col.a * 2.0 - 1.0; float cv = asin(clamp(v, -0.999, 0.999)) * 0.6366; vec3 f0 = mo(inf.z), f1 = mo(inf.w), b = col.rgb;
  float l = a.r / max(a.a, 0.01);
#ifndef THIEN_Y
  float m = 0.0; if (pat > 0.5 && a.r > 0.02) { m = hoav(pat, u, v, cv, floor(fract(dot(col2, vec3(12.99, 78.23, 37.72))) * 64.0), t); m = clamp(m * (0.72 + 0.55 * l), 0.0, 1.0); }
  b = mix(b, col2, m);
#endif
  float q = clamp((1.0 - a.a) * 2.38, 0.0, 1.0), g1 = a.g / max(a.a, 0.01); vec3 f = mix(f0, f1, q * q * (3.0 - 2.0 * q));
  float nh1 = ns(vec2(u * 30.0, cv * 9.0)); b *= 0.90 + 0.20 * nh1; vec3 cb = b * (0.52 + 1.02 * l), cf = f * (0.46 + 0.92 * g1);
#ifdef THIEN_Y
  float wy; vec3 y2; yk(n, b, f, col2, l, g1, u, cv, t, cb, y2, wy); cf = mix(cf, y2, 0.60); rk = 0.0;
#endif
  cf *= 0.66 + 0.34 * smoothstep(0.0, 0.30, q); cf = mix(cf, f * Tr.rgb * (1.05 + 0.45 * g1), 0.42 * q);
  vec3 c = a.r * cb + a.g * cf + a.b * mix(vec3(1.0), b, 0.50) * (0.80 + 0.20 * v) * (ap < 14.5 ? 0.05 + 0.047 * ap : 1.0);
  c = max(mix(vec3(dot(c, vec3(0.30, 0.59, 0.11))), c, 1.28), vec3(0.0));
  float w = clamp(0.04 + rk * 0.065, 0.0, 0.42); c = mix(c, c * (0.58 + 0.86 * rain(u * 1.3 + v * 0.55 + l * 0.35 + t * 0.05)), w * (0.40 + 0.60 * l));
  c += (a.r * b + a.b * 0.15) * caus(pos * 0.028, t) * 0.36 * clamp(0.45 - v, 0.0, 1.0);
  vec2 gv = vec2(0.0, -0.01), gl = vec2(0.0);
#ifdef GL_OES_standard_derivatives
  gv = vec2(dFdx(v), dFdy(v)); gl = vec2(dFdx(l), dFdy(l));
#endif
  float gm = max(length(gv), 0.0015); vec2 n2 = gv / gm * v * 0.86 - clamp(gl / gm * 0.17, -0.55, 0.55); vec3 N = normalize(vec3(n2, sqrt(max(0.06, 1.0 - dot(n2, n2)))));
  float ro = clamp(0.18 + 0.72 * nh1, 0.0, 1.0); vec3 L = normalize(vec3(0.42 * sin(t * 0.31), 0.80, 0.60)); float df = dot(N, L); vec3 H = normalize(L + vec3(0.0, 0.0, 1.0)); float sp = pow(max(dot(N, H), 0.0), mix(64.0, 9.0, ro)) * (1.15 - ro);
  float fr = 1.0 - N.z; fr *= fr; vec3 ev = mix(Da.rgb, Tr.rgb, clamp(N.z * N.y + 0.5, 0.0, 1.0)); float bo = a.r * smoothstep(0.02, 0.25, a.r);
  c *= mix(1.0, 0.70 + 0.50 * clamp(df * 0.7 + 0.3, 0.0, 1.0), bo); c *= 1.0 - 0.26 * bo * smoothstep(0.35, 1.0, v);
  c += bo * (ev * (0.05 + 0.50 * fr) * (1.1 - 0.6 * ro) + Tr.rgb * sp * 0.62);
  if (rk > 1.5) { vec2 g = vec2(u * 17.0, cv * 5.0); vec2 id = floor(g); float tw = pow(0.5 + 0.5 * sin(t * 1.7 + h1(id) * 60.0), 18.0); c += a.r * tw * smoothstep(0.30, 0.0, length(fract(g) - 0.5)) * step(0.62, h1(id + 5.0)) * (0.20 + 0.14 * rk); }
  c = gr(c / max(a.a, 0.05)) * a.a + max(c - a.a, 0.0) * 0.5; vec4 o = vec4(min(c, vec3(a.a * 1.35)), a.a) * (ap / 15.0);
#ifdef THIEN_Y
  o *= mix(1.0, wy, a.r / max(a.r + a.b, 0.01));
#endif
  return o;
}
vec4 phang(float t) { vec4 c = texture2D(Texture, uv) * col; if (inf.y > 0.5) c.rgb = nenc(c.rgb, uv, t); return vec4(c.rgb * c.a, c.a); }
vec4 chu() { float a = texture2D(Chu, uv).a * col.a; return vec4(col.rgb * a, a); }
vec4 bieu() { vec4 a = texture2D(Bt, uv); a.rgb = mix(a.rgb, vec3(dot(a.rgb, vec3(0.3, 0.59, 0.11)) * 0.62), inf.z); return vec4(a.rgb * col.rgb, a.a) * col.a; }
vec4 canh() { vec4 a = texture2D(Cn, uv); return vec4(a.rgb * col.rgb, a.a) * col.a; }"#;

/// loại hình: tranh nhân dạng, chữ, biểu tượng, khung giao diện
pub const GIAO: f32 = 21.0;
pub const CHU: f32 = 22.0;
pub const BT: f32 = 23.0;
pub const HOP: f32 = 24.0;
pub const TRANH: f32 = 25.0;
pub const NUI: f32 = 27.0;
pub const QUAI: f32 = 28.0;
pub const CA: f32 = 29.0;
pub const CHIEU: f32 = 30.0;
pub const CAY: f32 = 31.0; // cá mặc thiên y: như CA, 6 bit hoa văn và phẩm thành số chất liệu
pub fn pack(c: Color) -> f32 { let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round(); q(c.r) * 65536.0 + q(c.g) * 256.0 + q(c.b) }
pub fn vx(p: Vec2, u: f32, v: f32, c: Color, n: Vec4) -> Vertex { let p = crate::anhsang::soi(p); let mut w = Vertex::new(p.x, p.y, 0.0, u, v, c); w.normal = n; w }
pub fn grid(vs: Vec<Vertex>, w: usize) { // w: số đỉnh mỗi hàng
    let rows = vs.len() / w; let mut ids: Vec<u16> = Vec::with_capacity(rows * w * 6);
    for i in 0..rows - 1 { for j in 0..w - 1 { let a = (i * w + j) as u16; let b = a + w as u16; ids.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]); } }
    draw_mesh(&Mesh { vertices: vs, indices: ids, texture: None });
}
fn quad(p: [Vec2; 4], c: Color, n: Vec4) { let uv = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]; draw_mesh(&Mesh { vertices: (0..4).map(|i| vx(p[i], uv[i].0, uv[i].1, c, n)).collect(), indices: vec![0, 1, 2, 0, 2, 3], texture: None }); }

impl Gfx {
    /// vẽ bằng shader; trả về false nếu máy không chạy được shader. Shader đã bật sẵn từ đầu khung hình (Gfx::update) và không tắt giữa chừng
    fn on(&self, f: impl FnOnce()) -> bool { if self.fx.is_none() { return false; } f(); true }
    fn sq(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color, n: Vec4) { let s = self.s; quad([vec2(x - rx, y - ry) * s, vec2(x + rx, y - ry) * s, vec2(x + rx, y + ry) * s, vec2(x - rx, y + ry) * s], c, n); }
    pub fn fx_aura(&self, x: f32, y: f32, r: f32, c: Color, c2: Color, rk: usize, seed: f32) { self.on(|| self.sq(x, y, r, r * 0.86, c, vec4(2.0, pack(c2), seed, rk as f32))); }
    pub fn fx_circle(&self, x: f32, y: f32, r: f32, flat: f32, c: Color) { self.on(|| self.sq(x, y, r, r * flat, c, vec4(4.0, 0.0, 0.0, 0.0))); }
    pub fn fx_star(&self, x: f32, y: f32, r: f32, c: Color) { self.on(|| self.sq(x, y, r, r, c, vec4(6.0, 0.0, 0.0, 0.0))); }
    /// một con mắt (dùng chung mắt cá), r là bán kính tròng
    pub fn fx_mat(&self, x: f32, y: f32, r: f32, c: Color) { self.on(|| self.sq(x, y, r, r, c, vec4(3.0, pack(c), 0.0, 0.0))); }
    /// quầng sáng mềm, không có tia
    pub fn fx_quang(&self, x: f32, y: f32, r: f32, c: Color) { self.on(|| self.sq(x, y, r, r, c, vec4(6.0, 0.0, 1.0, 0.0))); }
    /// quầng màu phủ lên, không cộng sáng: khói, sương, trời hửng
    pub fn fx_suong(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color) { self.on(|| self.sq(x, y, rx, ry, c, vec4(6.0, 0.0, 2.0, 0.0))); }
    pub fn fx_ring(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color, q: f32) { if !self.on(|| self.sq(x, y, rx, ry, c, vec4(14.0, 0.0, q, 0.0))) { self.ring(x, y, rx * q.max(0.05), 2.0, alpha(c, 1.0 - q)); } }
    /// mây: lit là độ sáng chớp trong mây (0..1)
    pub fn fx_cloud(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color, c2: Color, lit: f32, sd: f32) { if !self.on(|| self.sq(x, y, rx, ry, c, vec4(16.0, pack(c2), lit, sd))) { self.ell(x, y, rx * 0.7, ry * 0.6, 0.0, alpha(c, c.a * 0.6)); } }
    pub fn fx_vortex(&self, x: f32, y: f32, r: f32, flat: f32, c: Color, c2: Color, i: f32) { if r < 1.0 { return; } if !self.on(|| self.sq(x, y, r, r * flat, c, vec4(17.0, pack(c2), i, 0.0))) { self.ell(x, y, r * 0.6, r * flat * 0.6, 0.0, alpha(c, 0.3)); } }
    /// trứng cao 2r; q: mức nứt 0..1
    pub fn fx_egg(&self, x: f32, y: f32, r: f32, rot: f32, c: Color, c2: Color, q: f32, sd: f32) { if !self.on(|| { let (cs, sn) = (rot.cos(), rot.sin()); let s = self.s; let r = r * 1.12; let p = |a: f32, b: f32| vec2(x + (a * cs - b * sn) * r, y + (a * sn + b * cs) * r) * s; quad([p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)], c, vec4(19.0, pack(c2), q, sd)); }) { self.ell(x, y, r * 0.78, r, rot, mix(c, c2, q * 0.6)); } }
    pub fn fx_pillar(&self, x: f32, y0: f32, y1: f32, w: f32, c: Color, c2: Color) { if !self.on(|| self.sq(x, (y0 + y1) / 2.0, w, (y1 - y0) / 2.0, c, vec4(18.0, pack(c2), 0.0, 0.0))) { self.rect(x - w * 0.4, y0, w * 0.8, y1 - y0, alpha(c, c.a * 0.35)); } }
    pub fn fx_shield(&self, x: f32, y: f32, r: f32, c: Color, a: f32) { if !self.on(|| self.sq(x, y, r, r, c, vec4(15.0, 0.0, 0.0, a))) { self.ring(x, y, r, 2.0, c); } }
    /// hình chữ nhật xoay: từ a tới b, rộng w mỗi bên
    fn strip(&self, a: Vec2, b: Vec2, w: f32, c: Color, n: Vec4) { let d = (b - a).normalize_or_zero(); let o = vec2(-d.y, d.x) * w; let s = self.s; quad([(a - o) * s, (b - o) * s, (b + o) * s, (a + o) * s], c, n); }
    pub fn fx_bolt(&self, a: Vec2, b: Vec2, w: f32, c: Color, sd: f32, i: f32) { if !self.on(|| self.strip(a, b, w, c, vec4(13.0, 0.0, sd % 50.0, i))) { self.line(a.x, a.y, b.x, b.y, 2.0, alpha(c, i)); } }
    /// lửa cháy từ gốc p theo hướng d
    pub fn fx_flame(&self, p: Vec2, d: Vec2, l: f32, w: f32, c: Color, c2: Color, sd: f32) { if !self.on(|| { let o = vec2(-d.y, d.x) * w; let e = p + d * l; let s = self.s; quad([(e - o) * s, (e + o) * s, (p + o) * s, (p - o) * s], c, vec4(11.0, pack(c2), sd % 50.0, 0.0)); }) { let o = vec2(-d.y, d.x) * w * 0.5; self.tri(p - o, p + o, p + d * l * 0.8, alpha(c, 0.7)); } }
    pub fn fx_wave(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color, c2: Color, q: f32) { if !self.on(|| self.sq(x, y, rx, ry, c, vec4(12.0, pack(c2), q, 0.0))) { self.ell(x, y, rx.abs() * 0.5, ry * 0.7, 0.0, alpha(c, 0.4)); } }
    pub fn fx_slash(&self, x: f32, y: f32, r: f32, rot: f32, c: Color, c2: Color, q: f32) { if !self.on(|| { let (cs, sn) = (rot.cos() * r, rot.sin() * r); let s = self.s; let p = |a: f32, b: f32| vec2(x + a * cs - b * sn, y + a * sn + b * cs) * s; quad([p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)], c, vec4(10.0, pack(c2), q, 0.0)); }) { self.line(x - rot.cos() * r, y - rot.sin() * r, x + rot.cos() * r, y + rot.sin() * r, 3.0, alpha(c, 1.0 - q)); } }
    /// dải sáng mờ dần ở mép; a0, a1: độ mờ hai đầu (0 đậm, 1 mờ)
    pub fn fx_beam(&self, a: Vec2, b: Vec2, w: f32, c: Color, a0: f32, a1: f32) { if w < 0.1 || (a - b).length() < 0.5 { return; } let (p, q) = if a1 > a0 { (b, a) } else { (a, b) }; let flat = a0 == a1;
        if !self.on(|| { let d = (q - p).normalize_or_zero(); let o = vec2(-d.y, d.x) * w; let s = self.s; let n = vec4(5.0, pack(mix(c, WHITE, 0.5)), 0.0, 0.0); let e = if flat { 0.25 } else { 1.0 }; draw_mesh(&Mesh { vertices: vec![vx((p - o) * s, 0.0, 0.0, c, n), vx((p + o) * s, 0.0, 1.0, c, n), vx((q - o) * s, e, 0.0, c, n), vx((q + o) * s, e, 1.0, c, n)], indices: vec![0, 1, 2, 1, 3, 2], texture: None }); }) { self.line(a.x, a.y, b.x, b.y, w * 0.5, alpha(c, 0.5)); } }
    /// vệt sáng theo đường bơi, điểm đầu là mới nhất
    pub fn fx_trail(&self, p: &[Vec2], w: f32, c: Color, c2: Color) {
        if p.len() < 3 { return; }
        self.on(|| { let s = self.s; let n = p.len(); let mut vs = vec![];
            for i in 0..n { let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize_or_zero(); let q = i as f32 / (n - 1) as f32; let o = vec2(-d.y, d.x) * w * (1.0 - q * 0.6); for (v, k) in [(0.0, -1.0), (1.0, 1.0)] { vs.push(vx((p[i] + o * k) * s, q, v, c, vec4(5.0, pack(c2), 0.0, 0.0))); } }
            grid(vs, 2); });
    }
    pub fn fx_water(&self, x: f32, y: f32, w: f32, h: f32, c: Color) { self.on(|| { let s = self.s; let n = vec4(7.0, 0.0, 0.0, h / w); let v = |a: f32, b: f32| vx(vec2(x + a * w, y + b * h) * s, a, b, c, n); draw_mesh(&Mesh { vertices: vec![v(0., 0.), v(1., 0.), v(1., 0.834), v(0., 0.834)], indices: vec![0, 1, 2, 0, 2, 3], texture: None }); }); } // cột nắng tắt hẳn ở 5/6 chiều sâu, phần dưới khỏi tô
    pub fn fx_floor(&self, x: f32, y: f32, w: f32, h: f32, c: Color) { self.on(|| { let s = self.s; let n = vec4(8.0, 0.0, 0.0, 0.0); let v = |a: f32, b: f32| vx(vec2(x + a * w, y + b * h) * s, a, b, c, n); draw_mesh(&Mesh { vertices: vec![v(0., 0.), v(1., 0.), v(1., 1.), v(0., 1.)], indices: vec![0, 1, 2, 0, 2, 3], texture: None }); }); }
    pub fn fx_rock(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color, moss: Color, seed: f32) -> bool { self.on(|| self.sq(x, y, rx * 1.25, ry * 1.5, c, vec4(9.0, pack(moss), seed, 0.0))) }
}
/// gen dựng sẵn cho trang trưng bày (thử hình)
pub fn demo_gene(k: &str, r: usize, p: &str, x: &str, hue: f64) -> crate::fish::Gene { let s = sp(k); crate::fish::Gene { r, hu: [hue, hue + 150.0], h: vf(&s["h0"]), t: vf(&s["t0"]), d: vf(&s["d0"]), p: p.into(), x: x.into(), ..Default::default() } }
