//! Cross platform system time access and FPS counters.

use crate::{get_context, text::draw_text};

/// Draws the current FPS on the screen. For extra customization, please use `draw_text` instead.
pub fn draw_fps() {
    draw_text(&format!("FPS: {}", get_fps()), 0., 16., 32., crate::WHITE);
}

/// Returns current FPS
pub fn get_fps() -> i32 {
    let context = get_context();

    (1. / context.frame_time) as i32
}

/// Đồng hồ giả cho ảnh thử (Đệ Nhất Ngư Tông thêm): đặt số khung n thì mọi nơi đều thấy giây n/60,
/// nên hai lần chạy cho ra đúng một tấm ảnh và so được từng điểm ảnh. 0 là dùng giờ thật.
static KHUNG_GIA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub fn dat_khung_gia(n: u32) {
    KHUNG_GIA.store(n, std::sync::atomic::Ordering::Relaxed);
}
pub fn khung_gia() -> u32 {
    KHUNG_GIA.load(std::sync::atomic::Ordering::Relaxed)
}
/// số giây từ mốc start, theo giờ thật hoặc giờ giả
pub(crate) fn gio(start: f64) -> f64 {
    match khung_gia() {
        0 => miniquad::date::now() - start,
        n => n as f64 / 60.0,
    }
}

/// Returns duration in seconds of the last frame drawn
pub fn get_frame_time() -> f32 {
    let context = get_context();
    if khung_gia() > 0 {
        return 1.0 / 60.0;
    }

    if crate::experimental::scene::in_fixed_update() {
        crate::experimental::scene::fixed_frame_time()
    } else {
        context.frame_time as f32
    }
}

/// Returns elapsed wall-clock time in seconds since start
///
/// Note that as real world time progresses during computation,
/// the value returned will change. Therefore if you want
/// your game logic update to happen at the same *in-game* time
/// for all game objects, you should call this function once
/// save the value and reuse it throughout your code.
pub fn get_time() -> f64 {
    let context = get_context();

    gio(context.start_time)
}
