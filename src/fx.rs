// Bộ vẽ bằng shader: vảy cá có khối, vây mềm trong suốt, hào quang, pháp trận, ánh nước.
// Mọi hình của game (cả hình phẳng và chữ, loại 0) đi chung một shader; loại hình và màu phụ gói trong thuộc tính `normal`
// của đỉnh, tranh nhân dạng gắn sẵn ở ảnh `Ng`, trang chữ đầu ở `Chu`, biểu tượng ở `Bt`, tranh cảnh ở `Cn`. Nhờ vậy cả bể cá gom được vào vài lệnh vẽ thay vì cả trăm: mỗi lần đổi
// shader hay đổi ảnh là một lệnh vẽ mới, và trên điện thoại chính số lệnh vẽ làm tụt hình.
use crate::data::*;
use crate::draw::{alpha, mix, Gfx};
use crate::fish::Look;
use macroquad::prelude::*;

const VS: &str = r#"#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; attribute vec4 normal;
varying highp vec2 uv; varying lowp vec4 col; varying lowp vec3 col2; varying highp vec4 inf; varying highp vec2 pos;
uniform mat4 Model; uniform mat4 Projection;
void main() {
  gl_Position = Projection * Model * vec4(position, 1.0);
  uv = texcoord; col = color0 / 255.0; pos = position.xy;
  float p = normal.y; float r = floor(p / 65536.0); p -= r * 65536.0; float g = floor(p / 256.0); col2 = vec3(r, g, p - g * 256.0) / 255.0;
  float kind = mod(normal.x, 32.0); inf = vec4(kind, floor(normal.x / 32.0 + 0.001), normal.z, normal.w);
}"#;

const FS: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv; varying lowp vec4 col; varying lowp vec3 col2; varying highp vec4 inf; varying highp vec2 pos;
uniform vec4 _Time; uniform sampler2D Texture; uniform sampler2D Ng; uniform sampler2D Chu; uniform sampler2D Bt; uniform sampler2D Cn; uniform sampler2D Ln; uniform sampler2D Bs; uniform float Sc;
#define NEN_Y 1674.0
float h1(vec2 p) { p = fract(p * vec2(0.1031, 0.1130)); p += dot(p, p.yx + 33.33); return fract((p.x + p.y) * p.x * 7.13); }
float ns(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(h1(i), h1(i + vec2(1.0, 0.0)), f.x), mix(h1(i + vec2(0.0, 1.0)), h1(i + vec2(1.0, 1.0)), f.x), f.y); }
float fb(vec2 p) { return ns(p) * 0.6 + ns(p * 2.1 + 7.3) * 0.28 + ns(p * 4.3 + 1.7) * 0.12; }
vec3 rain(float x) { return 0.5 + 0.5 * cos(6.2832 * (x + vec3(0.0, 0.33, 0.67))); }
float caus(vec2 p, float t) { vec2 q = p; float c = 0.0; for (int i = 0; i < 3; i++) { float k = float(i); q += vec2(sin(q.y * 1.3 + t * 0.7 + k), cos(q.x * 1.2 - t * 0.6 + k * 1.7)) * 0.8; c += abs(sin(q.x) * cos(q.y)); } c = 1.0 - c / 2.0; return c * c * c * step(0.0, c); }

vec4 body(float t) {
  float u = uv.x, v = uv.y, pat = inf.y, seed = floor(inf.w), det = fract(inf.w) * 1.1; float rk = floor(seed / 64.0); seed = mod(seed, 64.0);
  float av = abs(v); float cv = asin(clamp(v, -0.999, 0.999)) * 0.6366;
  vec3 n = vec3(0.0, v, sqrt(max(0.0, 1.0 - v * v)));
  vec3 b = col.rgb; vec3 k = col2;
  // hoa văn
  vec2 sp = vec2(u * 5.0 + seed * 3.7, cv * 1.5 + seed); float m = 0.0, edge = 0.0;
  if (pat < 0.5) m = 0.0;
  else if (pat < 1.5) { vec2 g = vec2(u * 9.0, cv * 3.2); vec2 id = floor(g); vec2 o = vec2(h1(id + seed), h1(id + seed + 9.0)) * 0.5 + 0.25; float d = length(fract(g) - o); m = smoothstep(0.27, 0.2, d) * step(0.35, h1(id + seed + 4.0)) * smoothstep(0.75, 0.2, v); }
  else if (pat < 2.5) { float w = (ns(vec2(cv * 3.0, seed)) - 0.5) * 0.05; for (int i = 0; i < 3; i++) { float c = 0.24 + float(i) * 0.25 + w; float d = abs(u - c - v * v * 0.02); m = max(m, smoothstep(0.052, 0.042, d)); edge = max(edge, smoothstep(0.066, 0.054, d) * smoothstep(0.042, 0.05, d)); } }
  else if (pat < 3.5) { float w = u * 34.0 + (fb(sp * 1.3) - 0.5) * 11.0; m = smoothstep(0.35, 0.62, sin(w)) * smoothstep(0.75, -0.1, v) * smoothstep(0.05, 0.2, u) * smoothstep(0.95, 0.8, u); }
  else if (pat < 4.5) { float f = fb(sp * vec2(0.9, 1.0)); f -= v * 0.13; m = smoothstep(0.5, 0.54, f); edge = smoothstep(0.46, 0.5, f) * (1.0 - m) * 0.4; }
  else if (pat < 5.5) { m = smoothstep(0.17, 0.11, abs(cv + 0.12 + sin(u * 9.0) * 0.03)) * smoothstep(0.04, 0.16, u) * smoothstep(0.98, 0.9, u); }
  else if (pat < 6.5) { float f = fb(vec2(u * 7.0 + t * 0.16, cv * 2.0 - t * 0.1 + seed)); m = smoothstep(0.35, 0.75, f - v * 0.35); }
  else { vec2 g = vec2(u * 11.0, cv * 4.0); vec2 id = floor(g); vec2 f = fract(g) - 0.5; float tw = 0.5 + 0.5 * sin(t * 2.5 + h1(id + seed) * 40.0); float s = max(0.0, 1.0 - length(f) * 3.2) + max(0.0, 0.12 - abs(f.x) * abs(f.y) * 22.0) * step(length(f), 0.42); m = clamp(s * tw * 1.7, 0.0, 1.0) * step(0.5, h1(id + seed + 2.0)); }
  b = mix(b, k, m); b *= 1.0 - edge * 0.65;
  float head = smoothstep(0.745, 0.775, u + v * v * 0.05);
  // vảy: hàng gần đầu nằm đè lên hàng sau
  vec2 g = vec2((1.0 - u) * 25.0, cv * 6.2 + 20.0); vec2 lc = vec2(0.0); float sd = 1.0, id = 0.0; float hit = 0.0;
  for (int i = -1; i < 2; i++) { float cx = floor(g.x) + float(i); float of = mod(cx, 2.0) * 0.5; float cy = floor(g.y - of + 0.5) + of; vec2 q = vec2(g.x - cx, g.y - cy); float d = length(q * vec2(0.68, 1.22)); if (hit < 0.5 && d < 0.95) { hit = 1.0; lc = q; sd = d; id = h1(vec2(cx, cy * 2.0)); } }
  float sm = det * (1.0 - head) * smoothstep(1.0, 0.8, av);
  float rim = smoothstep(0.62, 0.93, sd);
  n = normalize(n + vec3(lc.x * -0.30, lc.y * 0.42, 0.0) * sm);
  b *= mix(1.0, (0.86 + 0.26 * id) * (1.0 - rim * 0.45), sm);
  vec3 L = normalize(vec3(0.25, -0.78, 0.6)); float df = clamp(dot(n, L), 0.0, 1.0);
  vec3 H = normalize(L + vec3(0.0, 0.0, 1.0)); float sH = clamp(dot(n, H), 0.0, 1.0);
  float gloss = 0.35 + rk * 0.09;
  vec3 c = b * (0.42 + 0.78 * df) + b * b * 0.25;
  c += (pow(sH, 26.0) * 0.55 + pow(sH, 7.0) * 0.16) * gloss * 1.6 * mix(vec3(1.0), b + 0.35, 0.45);
  c += sm * smoothstep(0.25, 0.75, sd) * (1.0 - rim) * df * 0.16 * (b + 0.25);
  float tw = pow(0.5 + 0.5 * sin(t * 1.7 + id * 60.0 + u * 9.0), 14.0); c += sm * tw * step(0.55, id) * df * (0.25 + 0.14 * rk);
  c = mix(c, c * (0.62 + 0.8 * rain(u * 1.3 + v * 0.55 + id * 0.12 + t * 0.05)), clamp(0.07 + rk * 0.075, 0.0, 0.5) * (0.35 + 0.65 * sm));
  // má, mang, miệng
  float gl = abs(u + v * v * 0.05 - 0.765); c *= 1.0 - smoothstep(0.02, 0.0, gl) * 0.5 * smoothstep(0.9, 0.6, av); c += smoothstep(0.02, 0.0, abs(u + v * v * 0.05 - 0.787)) * 0.12 * smoothstep(0.7, 0.3, av);
  c *= 1.0 - smoothstep(0.05, 0.0, abs(v - 0.30 - (1.0 - u) * 1.2)) * smoothstep(0.93, 0.96, u) * 0.65;
  // viền sáng ngược và bóng bụng
  float fr = pow(1.0 - sqrt(max(0.0, 1.0 - v * v)), 2.2); c = mix(c, c * 0.45, smoothstep(0.1, 1.0, v) * 0.55); c += fr * vec3(0.32, 0.62, 0.66) * (v < 0.0 ? 0.9 : 0.35);
  c += b * caus(pos * 0.028 * (1.0), t) * 0.35 * clamp(-v + 0.45, 0.0, 1.0);
  float a = col.a * smoothstep(1.0, 0.94, av);
  return vec4(c * a, a);
}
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
vec4 quai() { vec4 a = texture2D(Bs, uv); vec3 c = a.rgb * col.rgb; c = mix(c, vec3(0.03, 0.05, 0.08) * a.a, inf.w); c = mix(c, vec3(a.a), inf.z); return vec4(c, a.a) * col.a; }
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
  float z = max(0.0, 1.0 - p.y * 1.2), a = s * z * sqrt(z) * 0.182; float asp = inf.w;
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
vec4 ringk() { float r = length(uv), q = inf.z; if (r > 1.0) return vec4(0.0); float R = 0.95 * (1.0 - pow(1.0 - q, 2.6)); float w = 0.22 * (1.0 - q) + 0.015; float m = smoothstep(w, 0.0, abs(r - R)) ; float in1 = smoothstep(R, R - 0.5, r) * 0.0 + step(r, R) * pow(r / max(R, 0.01), 4.0) * 0.35; return vec4(mix(col.rgb, vec3(1.0), m * m * 0.7) * (m + in1) * (1.0 - q) * smoothstep(1.0, 0.93, r) * col.a * 1.3, 0.0); }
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
float sdb(vec2 p, vec2 b, float r) { vec2 q = abs(p) - b + r; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r; }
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
vec4 nen(float t) { // nền bể: bầu nước và bốn lớp cảnh, mép lấy từ kênh R G B A của tranh
  float i = floor((uv.x * 2048.0 - 1.0) / 409.0), x = (uv.x * 2048.0 - 1.0 - i * 409.0) / 408.0, y = (uv.y * 2048.0 - NEN_Y) / 372.0, h = 1.0 - col.a; vec3 xa = col2, gan = mo(inf.z), sg = mo(inf.w); float X = x * 2.0 - 1.0;
  float lx = clamp(x + sin(t * 1.1 + x * 9.0 + y * 5.0) * 0.007 * smoothstep(1.0, 0.72, y), 0.004, 0.996); vec4 d = texture2D(Cn, uv), u = texture2D(Cn, uv - vec2(0.0010, 0.0017)); d.a = texture2D(Cn, vec2((1.0 + i * 409.0 + lx * 408.0) / 2048.0, uv.y)).a;
  vec3 c = col.rgb + sg * exp(-(X * X * 2.6 + h * h * 4.6)) * inf.y * 0.01; vec4 w = vec4(0.085, 0.040, 0.018, 0.012), m = smoothstep(0.5 - w, 0.5 + w, d) * vec4(0.55, 0.80, 0.93, 1.0), rim = clamp((d - u) * 9.0, 0.0, 1.0) * smoothstep(vec4(0.80, 0.70, 0.64, 0.62), vec4(0.48), d) * vec4(0.20, 0.30, 0.34, 0.20); vec3 sm = (col.rgb + xa) * 0.5; float mist = clamp((y - 0.35) * 1.3, 0.0, 1.0) * 0.62;
  c = mix(c, mix(xa, sm, mist) + sg * rim.r, m.r); c = mix(c, mix(mix(xa, gan, 0.34), sm, mist * 0.66) + sg * rim.g, m.g); c = mix(c, mix(mix(xa, gan, 0.68), sm, mist * 0.30) + sg * rim.b, m.b); c = mix(c, gan + sg * rim.a, m.a);
  return vec4(c * (1.0 - 0.22 * X * X * h), 1.0);
}
void main() {
  float t = _Time.x, k = inf.x; vec4 o;
  if (k < 0.5) { vec4 c = texture2D(Texture, uv) * col; o = vec4(c.rgb * c.a, c.a); }
  else if (k < 5.5) { if (k < 1.5) o = fin(t); else if (k < 2.5) o = aura(t); else if (k < 3.5) o = eye(t); else if (k < 4.5) o = circ(t); else o = trail(t); }
  else if (k < 9.5) { if (k < 6.5) o = star(); else if (k < 7.5) o = water(t); else if (k < 8.5) o = floorl(t); else o = rock(t); }
  else if (k < 14.5) { if (k < 10.5) o = slash(inf.z); else if (k < 11.5) o = flame(t); else if (k < 12.5) o = wavek(t); else if (k < 13.5) o = bolt(); else o = ringk(); }
  else if (k < 19.5) { if (k < 15.5) o = shieldk(t); else if (k < 16.5) o = cloud(t); else if (k < 17.5) o = vortex(t); else if (k < 18.5) o = pillar(t); else o = egg(t); }
  else if (k < 20.5) o = body(t); else if (k < 21.5) o = giao(t); else if (k < 22.5) { float a = texture2D(Chu, uv).a * col.a; o = vec4(col.rgb * a, a); }
  else if (k < 23.5) { vec4 a = texture2D(Bt, uv); a.rgb = mix(a.rgb, vec3(dot(a.rgb, vec3(0.3, 0.59, 0.11)) * 0.62), inf.z); o = vec4(a.rgb * col.rgb, a.a) * col.a; } else if (k < 24.5) o = hop(t); else if (k < 25.5) { vec4 a = texture2D(Cn, uv); o = vec4(a.rgb * col.rgb, a.a) * col.a; } else if (k < 26.5) o = nen(t); else if (k < 27.5) o = nui(); else o = quai();
  gl_FragColor = o;
}"#;

/// loại hình: thân cá, tranh nhân dạng, chữ, biểu tượng, khung giao diện
pub const THAN: f32 = 20.0;
pub const GIAO: f32 = 21.0;
pub const CHU: f32 = 22.0;
pub const BT: f32 = 23.0;
pub const HOP: f32 = 24.0;
pub const TRANH: f32 = 25.0;
pub const NEN: f32 = 26.0;
pub const NUI: f32 = 27.0;
pub const QUAI: f32 = 28.0;
pub fn load() -> Option<Material> {
    if std::env::var("NGU_NOFX").is_ok() { return None; }
    use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
    // alpha nhân sẵn: alpha 0 là ánh sáng cộng thêm, alpha 1 là vật thể đặc
    let b = BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
    // bỏ ghi chú trước khi gửi cho máy: chuẩn GLSL ES chỉ cho phép chữ ASCII, có máy từ chối cả trong ghi chú
    let gon = |s: &str| s.lines().map(|l| l.split("//").next().unwrap_or("").trim_end()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n"); let (vs, mut fs) = (gon(VS), gon(FS)); if let Ok(l) = std::env::var("NGU_TAT") { for k in l.split(',') { fs = fs.replace(&format!("o = {}(t)", k), "o = vec4(0.0)").replace(&format!("o = {}()", k), "o = vec4(0.0)"); } } // đo từng loại hình tốn bao nhiêu
    debug_assert!(vs.is_ascii() && fs.is_ascii());
    match load_material(ShaderSource::Glsl { vertex: &vs, fragment: &fs }, MaterialParams { pipeline_params: PipelineParams { color_blend: Some(b), alpha_blend: Some(b), ..Default::default() }, textures: vec!["Ng".into(), "Chu".into(), "Bt".into(), "Cn".into(), "Ln".into(), "Bs".into()], uniforms: vec![macroquad::miniquad::UniformDesc::new("Sc", macroquad::miniquad::UniformType::Float1)], ..Default::default() }) { Ok(m) => Some(m), Err(e) => { eprintln!("shader: {:?}", e); crate::nhatky::loi(format!("Shader không chạy: {:?}", e)); None } }
}
pub fn pack(c: Color) -> f32 { let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round(); q(c.r) * 65536.0 + q(c.g) * 256.0 + q(c.b) }
pub fn vx(p: Vec2, u: f32, v: f32, c: Color, n: Vec4) -> Vertex { let mut w = Vertex::new(p.x, p.y, 0.0, u, v, c); w.normal = n; w }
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
    /// rong lá: thân uốn, lá là dải vây mềm
    pub fn fx_kelp(&self, x: f32, y: f32, h: f32, w: f32, t: f32, c: Color, c2: Color) -> bool {
        self.on(|| { let s = self.s; let n = 16; let at = |q: f32| vec2(x + ((t * 0.9 + q * 3.2 + x).sin() * 0.075 + (t * 0.37 + x * 2.0).sin() * 0.05) * h * q, y - q * h);
            let nn = vec4(1.0 + 32.0 * 2.0, pack(c2), 0.0, 0.8);
            for i in 1..n { let q = i as f32 / n as f32; let p = at(q); let sd = if i % 2 == 0 { 1.0 } else { -1.0 }; let l = w * (2.6 - q * 1.5); let an = -1.0 + (t * 1.1 + i as f32 * 0.6 + x).sin() * 0.16; let d = vec2(an.cos() * sd, an.sin()); let o = vec2(-d.y, d.x); let mut vs = vec![];
                for j in 0..=5 { let k = j as f32 / 5.0; let m = p + d * l * k + vec2(0.0, -k * k * l * 0.25); let b = o * w * 0.34 * (k * 2.7 + 0.35).sin().max(0.0); vs.push(vx((m - b) * s, k * 0.94, 0.05, c, nn)); vs.push(vx((m + b) * s, k * 0.94, 0.95, c, nn)); } grid(vs, 2); }
            let mut vs = vec![]; for i in 0..=n { let q = i as f32 / n as f32; let p = at(q); let b = w * 0.16 * (1.0 - q * 0.7); vs.push(vx((p - vec2(b, 0.0)) * s, 0.1, 0.1, mix(c, c2, q * 0.5), nn)); vs.push(vx((p + vec2(b, 0.0)) * s, 0.1, 0.9, mix(c, c2, q * 0.5), nn)); } grid(vs, 2); })
    }

    /// cá vẽ bằng shader. face nằm giữa -1 và 1 thì cá đang quay đầu
    pub fn fish_fx(&self, k: &str, lk: &Look, x: f32, y: f32, size: f32, face: f32, t: f32, tilt: f32, dim: f32) -> bool {
        if self.fx.is_none() { return false; }
        let shp = shape(k); let s = self.s;
        let pf: Vec<[f32; 3]> = shp["pf"].as_array().map(|a| a.iter().map(|p| [vf(&p[0]) as f32, vf(&p[1]) as f32, vf(&p[2]) as f32]).collect()).unwrap_or(vec![[0., 0.2, 0.2], [1., 0.2, 0.2]]);
        let tail = vs(&shp["tail"]); let tlen = vf(&shp["tl"]) as f32 * lk.t.clamp(0.5, 2.0);
        let fin_of = |v: &serde_json::Value| [vf(&v[0]) as f32, vf(&v[1]) as f32, vf(&v[2]) as f32];
        let (dor, an) = (fin_of(&shp["dor"]), fin_of(&shp["an"]));
        let len = size * 2.3 * shp["len"].as_f64().unwrap_or(1.0) as f32; let hk = lk.h.clamp(0.6, 1.6); let hgt = size * 0.95;
        // quay đầu: bề ngang co lại theo góc quay, không co về 0
        let fc = if face.abs() < 0.16 { 0.16 * if face < 0.0 { -1.0 } else { 1.0 } } else { face };
        let (cs, sn) = (tilt.cos(), tilt.sin());
        let tp = |lx: f32, ly: f32| -> Vec2 { let lx = lx * fc; vec2(x + lx * cs - ly * sn, y + lx * sn + ly * cs) * s };
        let dv = |c: Color| { let g = 0.3 + 0.7 * dim; Color::new(c.r * g, c.g * g, c.b * g, if dim < 0.6 { 0.35 + dim } else { 1.0 }) };
        // sống lưng cá: sóng lớn dần về đuôi (kiểu ABZU)
        let wave = |u: f32| { let q = 1.0 - u; (t * 6.0 - q * -0.0 + u * 4.2).sin() * size * (0.015 + 0.10 * q * q) };
        // Catmull-Rom cho đường viền mượt
        let prof = |u: f32| -> (f32, f32) { let n = pf.len(); let mut i = 0; while i + 2 < n && u > pf[i + 1][0] { i += 1; } let g = |j: i32| pf[j.clamp(0, n as i32 - 1) as usize]; let (a, b, c, d) = (g(i as i32 - 1), g(i as i32), g(i as i32 + 1), g(i as i32 + 2)); let q = ((u - b[0]) / (c[0] - b[0]).max(1e-4)).clamp(0.0, 1.0); let f = |z: usize| (0.5 * (2.0 * b[z] + (c[z] - a[z]) * q + (2.0 * a[z] - 5.0 * b[z] + 4.0 * c[z] - d[z]) * q * q + (3.0 * b[z] - a[z] - 3.0 * c[z] + d[z]) * q * q * q)).max(0.03) * hk;
            // bo tròn mõm
            let m = if u > 0.93 { (1.0 - ((u - 0.93) / 0.07).powi(2)).max(0.0).sqrt() } else { 1.0 }; (f(1) * m, f(2) * m) };
        let ux = |u: f32| (u - 0.5) * len;
        let grad = |v: &Vec<Color>, q: f32| { let z = q * (v.len() - 1) as f32; let i = (z.floor() as usize).min(v.len() - 2); mix(v[i], v[i + 1], z - i as f32) };
        let (f0, f1) = if lk.fm.len() >= 2 { (*lk.fm.last().unwrap(), lk.fm[0]) } else { (mix(lk.f, lk.a, 0.35), mix(lk.f, WHITE, 0.25)) };
        let (f0, f1) = (dv(mix(f0, lk.a, 0.2)), dv(f1));
        let seed = (k.bytes().map(|b| b as u32).sum::<u32>() + (lk.a.r * 91.0) as u32 + (lk.f.g * 57.0) as u32) % 64;
        let det = ((size * s - 9.0) / 22.0).clamp(0.0, 0.9); let sw = seed as f32 + 64.0 * lk.r as f32 + det;
        let fnm = |rays: f32| vec4(1.0 + 32.0 * rays, pack(f1), t % 100.0, sw);
        self.on(|| {
            // một mảnh vây: gốc -> ngọn, theo từng tia, ngọn trễ nhịp hơn gốc
            let sheet = |rays: usize, seg: usize, nr: f32, c: Color, f: &dyn Fn(f32, f32) -> Vec2| { let n = fnm(nr); let mut vs = Vec::with_capacity((rays + 1) * (seg + 1)); for i in 0..=rays { let a = i as f32 / rays as f32; for j in 0..=seg { let q = j as f32 / seg as f32; let p = f(a, q); vs.push(vx(tp(p.x, p.y), q, a, c, n)); } } grid(vs, seg + 1); };
            let (top0, bot0) = prof(0.03);
            let tails: &[f32] = if lk.x.contains('k') { &[-0.34, 0.34] } else { &[0.0] };
            for &off in tails {
                let tl = tlen * size * (1.12 + 0.05 * lk.r as f32); let base = vec2(ux(0.0), wave(0.0));
                let spread = match tail { "fork" | "moon" => 0.72, "half" => 0.98, "veil" => 0.86, "tri" | "sword" => 0.5, _ => 0.62 };
                let soft = match tail { "veil" | "half" | "flame" => 0.34, "moon" | "stub" => 0.1, _ => 0.2 };
                sheet(26, 9, 11.0, f0, &|a, q| { let kq = a * 2.0 - 1.0;
                    let rr = tl * match tail { "fan" => 1.0 + 0.05 * (kq * 13.0).cos(), "half" => 1.02 + 0.06 * (kq * 22.0).cos(), "veil" => 0.86 + 0.42 * (kq * 4.2 + 0.4).sin().abs(), "fork" => 0.46 + 0.68 * kq.abs().powf(1.4), "moon" => 0.26 + 0.9 * kq * kq, "flame" => 0.6 + 0.6 * (kq * 5.0 + t * 0.4).sin().abs(), "sword" => if kq > 0.5 { 0.8 + 3.0 * (kq - 0.5) } else { 0.78 + 0.1 * kq * kq }, "stub" => 0.9 + 0.05 * (kq * 12.0).cos(), "tri" => 0.8 + 0.3 * (1.0 - kq.abs() * 3.0).max(0.0), _ => 1.0 - 0.14 * kq * kq };
                    let an = std::f32::consts::PI - kq * spread * (0.55 + 0.45 * q) + off * (1.0 - q * 0.3) + (t * 6.0 - 1.0 - q * 1.6).sin() * 0.26 * q.sqrt();
                    let r = rr * q; let rip = (t * 4.6 - q * 5.0 + kq * 3.4 + off * 3.0).sin() * soft * q * q * size * 0.55;
                    vec2(base.x + size * 0.12 + an.cos() * r, base.y + kq * (top0 + bot0) * 0.42 * hgt * (1.0 - q) - an.sin() * 0.0 + (std::f32::consts::PI - an).sin() * r * 1.05 + rip + soft * 0.5 * q * q * size) });
            }
            let dk = lk.d.clamp(0.5, 2.2);
            let edge = |spec: [f32; 3], top: bool| { let h = spec[2] * if top { dk } else { 1.0 } * size * 1.12;
                sheet(18, 5, 9.0, f0, &|a, q| { let u = spec[0] + (spec[1] - spec[0]) * a; let (pt, pb) = prof(u); let e = if top { -pt } else { pb } * hgt; let fh = (std::f32::consts::PI * (0.10 + 0.80 * a.powf(0.8))).sin().max(0.0).powf(0.8) * h * (1.0 + 0.07 * (a * 40.0).cos()); let rip = (t * 4.0 + a * 5.0 - q * 2.5).sin() * 0.09 * q * h;
                    vec2(ux(u) - q * q * size * (0.30 + 0.25 * (1.0 - a)) + rip, e * 0.80 + wave(u) + if top { -fh * q } else { fh * q }) }); };
            edge(dor, true); edge(an, false);
            // vây ngực phía xa
            let big = if lk.x.contains('b') { 1.9 } else { 1.0 };
            let pec = |back: bool| { let (pt, pb) = prof(0.70); let o = vec2(ux(0.70), wave(0.70) + (pb - pt) * hgt * 0.2 + pb * hgt * if back { 0.55 } else { 0.38 }); let fl = (t * 3.4 + if back { 1.6 } else { 0.0 }).sin();
                sheet(12, 5, 6.0, if back { mix(f0, BLACK, 0.35) } else { f0 }, &|a, q| { let an = 0.35 + a * 0.85 + fl * 0.22 * (0.4 + q); let r = size * 0.62 * big * (0.72 + 0.4 * (a * 2.6).sin()) * q; vec2(o.x - an.cos() * r, o.y + an.sin() * r + (a - 0.5) * size * 0.10) }); };
            pec(true);
            // bờm lửa
            if lk.x.contains('m') { let (c0, c1) = (dv(hex("#ff5a1e")), dv(hex("#ffe08a"))); for i in 0..7 { let u = 0.58 + i as f32 * 0.052; let (pt, _) = prof(u); let o = vec2(ux(u), wave(u) - pt * hgt * 0.8); let l = size * (0.62 + 0.2 * (t * 5.0 + i as f32 * 1.7).sin()); let nn = vec4(1.0 + 32.0, pack(c1), 0.0, 192.8); let mut vs = vec![]; for j in 0..=6 { let q = j as f32 / 6.0; let b = size * 0.13 * (1.0 - q); let p = vec2(o.x - q * l * 0.75 + (t * 7.0 + q * 5.0 + i as f32).sin() * size * 0.06 * q, o.y - q * l * 0.7); let (a1, a2) = (tp(p.x - b, p.y), tp(p.x + b, p.y)); vs.push(vx(a1, q * 0.93, 0.06, c0, nn)); vs.push(vx(a2, q * 0.93, 0.94, c0, nn)); } grid(vs, 2); } }
            // thân
            let pat = match lk.p.as_str() { "dot" => 1.0, "band" => 2.0, "tiger" => 3.0, "patch" => 4.0, "line" | "stripe" => 5.0, "flame" => 6.0, "star" => 7.0, _ => 0.0 };
            let nb = vec4(THAN + 32.0 * pat, pack(dv(lk.k)), t % 100.0, sw); let (m, w) = (34, 9); let mut vs = Vec::with_capacity((m + 1) * w);
            for i in 0..=m { let u = i as f32 / m as f32; let (pt, pb) = prof(u); let y0 = wave(u); let (ct, cb) = if lk.m.len() >= 2 { let c = grad(&lk.m, u); (mix(c, BLACK, 0.10), mix(c, lk.b, 0.6)) } else { (mix(lk.a, BLACK, 0.08), lk.b) };
                for j in 0..w { let v = j as f32 / (w - 1) as f32 * 2.0 - 1.0; let z = ((v + 0.55) / 1.35).clamp(0.0, 1.0); let c = mix(ct, cb, z * z * (3.0 - 2.0 * z)); let yy = if v < 0.0 { v * pt } else { v * pb } * hgt + y0; vs.push(vx(tp(ux(u), yy), u, v, dv(c), nb)); } }
            grid(vs, w);
            pec(false);
            // sừng rồng
            if lk.x.contains('s') { let (pt, _) = prof(0.84); for o in [0.05f32, 0.0] { let c = dv(if o > 0.0 { hex("#a8823e") } else { hex("#f2d998") }); let nn = vec4(1.0, pack(dv(hex("#fff4d0"))), 0.0, 0.5); let mut vs = vec![]; for j in 0..=7 { let q = j as f32 / 7.0; let p = vec2(ux(0.85 - o) - q * size * 0.62, wave(0.85) - pt * hgt * 0.8 - (q * 1.9).sin() * size * 0.42); let b = size * 0.07 * (1.0 - q * 0.85); vs.push(vx(tp(p.x, p.y - b), q * 0.8, 0.1, c, nn)); vs.push(vx(tp(p.x, p.y + b), q * 0.8, 0.9, c, nn)); } grid(vs, 2); } }
            // mắt: tròng ánh kim, mí xếch
            let (pt, _) = prof(0.875); let e = vec2(ux(0.875), wave(0.875) - pt * hgt * 0.26); let er = (size * 0.12).max(1.3) * if shp["big"].is_null() { 1.0 } else { 1.1 };
            let ic = match lk.r { 0 => hex("#d8a23a"), 1 => hex("#f0b838"), 2 => hex("#ffc94a"), 3 => hex("#ff8a3a"), 4 => hex("#ffe27a"), 5 => hex("#d07aff"), _ => hex("#8af0ff") };
            let c4 = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b): (f32, f32)| tp(e.x + a * er, e.y + b * er)); quad(c4, dv(ic), vec4(3.0, pack(dv(lk.a)), 0.0, 0.0));
            if lk.r >= 3 { let p = tp(e.x, e.y) / s; self.sq(p.x + er * 0.3 * fc, p.y - er * 0.35, er * 1.9, er * 1.5, alpha(ic, 0.22 + 0.1 * (t * 1.3).sin()), vec4(6.0, 0.0, 0.0, 0.0)); }
            // râu rồng
            if lk.x.contains('r') || !shp["bar"].is_null() { let long = if lk.x.contains('r') { 1.25 } else { 0.42 }; let (pt, pb) = prof(0.96); let c = dv(if long > 1.0 { hex("#ffe9a8") } else { mix(lk.b, lk.f, 0.4) }); let nn = vec4(1.0, pack(c), 0.0, 0.5);
                for sd in [-0.35f32, 1.0] { let mut vs = vec![]; for j in 0..=12 { let q = j as f32 / 12.0; let p = vec2(ux(0.965) - q * size * long * 0.85, wave(0.96) + (pb - pt) * hgt * 0.2 + pb * hgt * 0.45 + (0.55 + sd * 0.4) * q * size * 0.55 * long.min(1.0) + (t * 2.6 - q * 4.5 + sd).sin() * size * 0.13 * q * long + q * size * 0.16); let b = size * 0.032 * (1.0 - q * 0.75) + 0.25; vs.push(vx(tp(p.x, p.y - b), q * 0.8, 0.1, c, nn)); vs.push(vx(tp(p.x, p.y + b), q * 0.8, 0.9, c, nn)); } grid(vs, 2); } }
        })
    }
}
/// gen dựng sẵn cho trang trưng bày (thử hình)
pub fn demo_gene(k: &str, r: usize, p: &str, x: &str, hue: f64) -> crate::fish::Gene { let s = sp(k); crate::fish::Gene { r, hu: [hue, hue + 150.0], h: vf(&s["h0"]), t: vf(&s["t0"]), d: vf(&s["d0"]), p: p.into(), x: x.into(), ..Default::default() } }
