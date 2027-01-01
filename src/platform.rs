// Gọi sang Java trên Android: thư mục lưu game và tự cập nhật.
// Trên máy tính các hàm này không làm gì (để chạy thử).

#[cfg(target_os = "android")]
mod imp {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ndk_utils, ACTIVITY};
    use std::ffi::CString;

    /// Mỗi lần gọi mở một khung tham chiếu cục bộ rồi giải phóng, tránh tràn bảng tham chiếu JNI
    unsafe fn with_env<T>(f: impl FnOnce(*mut ndk_sys::JNIEnv) -> T) -> T {
        let env = attach_jni_env();
        (**env).PushLocalFrame.unwrap()(env, 32);
        let r = f(env);
        (**env).PopLocalFrame.unwrap()(env, std::ptr::null_mut());
        r
    }
    unsafe fn jstr(env: *mut ndk_sys::JNIEnv, s: &str) -> ndk_sys::jobject {
        let c = CString::new(s).unwrap_or_default();
        (**env).NewStringUTF.unwrap()(env, c.as_ptr())
    }
    unsafe fn rstr(env: *mut ndk_sys::JNIEnv, o: ndk_sys::jobject) -> String {
        if o.is_null() { return String::new(); }
        ndk_utils::get_utf_str!(env, o)
    }

    pub fn files_dir() -> Option<String> {
        let s = unsafe { with_env(|env| { let o = ndk_utils::call_object_method!(env, ACTIVITY, "ngFilesDir", "()Ljava/lang/String;"); rstr(env, o) }) };
        if s.is_empty() { None } else { Some(s) }
    }
    pub fn version_code() -> i32 { unsafe { with_env(|env| ndk_utils::call_int_method!(env, ACTIVITY, "ngVersionCode", "()I")) } }
    pub fn check_update(url: &str) { unsafe { with_env(|env| { let u = jstr(env, url); ndk_utils::call_void_method!(env, ACTIVITY, "ngCheckUpdate", "(Ljava/lang/String;)V", u) }) } }
    pub fn check_state() -> i32 { unsafe { with_env(|env| ndk_utils::call_int_method!(env, ACTIVITY, "ngCheckState", "()I")) } }
    pub fn version_text() -> String { unsafe { with_env(|env| { let o = ndk_utils::call_object_method!(env, ACTIVITY, "ngVersionText", "()Ljava/lang/String;"); rstr(env, o) }) } }
    pub fn can_install() -> bool { unsafe { with_env(|env| ndk_utils::call_bool_method!(env, ACTIVITY, "ngCanInstall", "()Z") != 0) } }
    pub fn open_install_settings() { unsafe { with_env(|env| ndk_utils::call_void_method!(env, ACTIVITY, "ngOpenInstallSettings", "()V")) } }
    pub fn download(url: &str, name: &str) -> bool {
        unsafe { with_env(|env| { let u = jstr(env, url); let n = jstr(env, name); ndk_utils::call_bool_method!(env, ACTIVITY, "ngDownload", "(Ljava/lang/String;Ljava/lang/String;)Z", u, n) != 0 }) }
    }
    pub fn download_progress() -> i32 { unsafe { with_env(|env| ndk_utils::call_int_method!(env, ACTIVITY, "ngDownloadProgress", "()I")) } }
    pub fn install() -> bool { unsafe { with_env(|env| ndk_utils::call_bool_method!(env, ACTIVITY, "ngInstall", "()Z") != 0) } }
    pub fn copy(t: &str) { unsafe { with_env(|env| { let u = jstr(env, t); ndk_utils::call_void_method!(env, ACTIVITY, "ngCopy", "(Ljava/lang/String;)V", u) }) } }
    /// ghi tệp vào Tải xuống/DeNhatNguTong ở luồng khác; gui: ghi xong thì mở khung gửi sang ứng dụng khác
    pub fn luu_tep(ten: &str, noi: &str, gui: bool) { unsafe { with_env(|env| { let a = jstr(env, ten); let b = jstr(env, noi); ndk_utils::call_void_method!(env, ACTIVITY, "ngLuuTep", "(Ljava/lang/String;Ljava/lang/String;Z)V", a, b, gui as std::os::raw::c_int) }) } }
    /// 0 chưa ghi, 1 đang ghi, 2 xong, 3 lỗi, 4 máy không hỗ trợ
    pub fn luu_state() -> i32 { unsafe { with_env(|env| ndk_utils::call_int_method!(env, ACTIVITY, "ngLuuState", "()I")) } }
    pub fn chon_tep() { unsafe { with_env(|env| ndk_utils::call_void_method!(env, ACTIVITY, "ngChonTep", "()V")) } }
    /// 0 chưa chọn, 1 đang chọn, 2 đọc xong, 3 người chơi bỏ, 4 lỗi
    pub fn chon_state() -> i32 { unsafe { with_env(|env| ndk_utils::call_int_method!(env, ACTIVITY, "ngTepState", "()I")) } }
    pub fn chon_text() -> String { unsafe { with_env(|env| { let o = ndk_utils::call_object_method!(env, ACTIVITY, "ngTepText", "()Ljava/lang/String;"); rstr(env, o) }) } }
    /// clipboard đọc trên luồng giao diện: gọi lần đầu để yêu cầu, các khung hình sau đọc kết quả
    pub fn paste() -> String { unsafe { with_env(|env| { let o = ndk_utils::call_object_method!(env, ACTIVITY, "ngPaste", "()Ljava/lang/String;"); rstr(env, o) }) } }
    /// tần số quét màn hình đang chạy, và cao nhất máy có
    pub fn hz() -> i32 { unsafe { with_env(|env| ndk_utils::call_int_method!(env, ACTIVITY, "ngHz", "()I")) } }
    pub fn hz_max() -> i32 { unsafe { with_env(|env| ndk_utils::call_int_method!(env, ACTIVITY, "ngHzMax", "()I")) } }
    // Báo cho hệ thống biết luồng vẽ làm mất bao lâu mỗi khung hình để CPU giữ xung vừa đủ, không tụt nhịp (PerformanceHintManager, Android 12+).
    // 0 chưa thử, 1 chạy được, 2 không dùng. Lần gọi đầu có đặt cờ: nếu máy làm game văng đúng lúc đó thì lần mở sau bỏ qua.
    static NHIP: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
    pub fn nhip() -> &'static str { match NHIP.load(std::sync::atomic::Ordering::Relaxed) { 1 => "có", 2 => "máy không hỗ trợ", _ => "chưa" } }
    pub fn cong(us: i32) {
        use std::sync::atomic::Ordering::Relaxed; extern "C" { fn gettid() -> i32; }
        let k = NHIP.load(Relaxed); if k == 2 || us <= 0 { return; }
        let co = if k == 0 { crate::game::State::save_path().with_file_name("thu_nhip.txt") } else { Default::default() };
        if k == 0 { if co.exists() { NHIP.store(2, Relaxed); crate::nhatky::canh("Bỏ qua giữ nhịp CPU vì lần trước game văng ở bước này"); return; } let _ = std::fs::write(&co, "1"); }
        let r = unsafe { with_env(|env| ndk_utils::call_int_method!(env, ACTIVITY, "ngCong", "(II)I", gettid() as std::os::raw::c_int, us as std::os::raw::c_int)) };
        if k == 0 { let _ = std::fs::remove_file(&co); NHIP.store(if r == 1 { 1 } else { 2 }, Relaxed); }
    }
    pub fn rung(ms: i32, manh: i32) { unsafe { with_env(|env| ndk_utils::call_void_method!(env, ACTIVITY, "ngRung", "(II)V", ms as std::os::raw::c_int, manh as std::os::raw::c_int)) } }
    pub fn open_url(url: &str) { unsafe { with_env(|env| { let u = jstr(env, url); ndk_utils::call_void_method!(env, ACTIVITY, "ngOpenUrl", "(Ljava/lang/String;)V", u) }) } }
}

#[cfg(not(target_os = "android"))]
mod imp {
    // NGU_FAKE_UPDATE=1 để giả lập có bản mới khi chạy thử trên máy tính
    fn fake() -> bool { std::env::var("NGU_FAKE_UPDATE").is_ok() }
    #[allow(dead_code)] // chỉ bản Android dùng
    pub fn files_dir() -> Option<String> { None }
    pub fn version_code() -> i32 { 1 }
    pub fn check_update(_url: &str) {}
    pub fn check_state() -> i32 { if fake() { 2 } else { 0 } }
    pub fn version_text() -> String {
        if fake() { r#"{"code":99,"name":"9.9.9","apk":"https://example.invalid/a.apk","notes":"Bản thử: thêm lai giống cá, Dược viên và Đan phòng."}"#.into() } else { String::new() }
    }
    pub fn can_install() -> bool { true }
    pub fn open_install_settings() {}
    pub fn download(_url: &str, _name: &str) -> bool { false }
    pub fn download_progress() -> i32 { -1 }
    pub fn install() -> bool { false }
    pub fn rung(_ms: i32, _manh: i32) {}
    pub fn open_url(_url: &str) {}
    pub fn hz() -> i32 { 60 }
    pub fn hz_max() -> i32 { 60 }
    pub fn nhip() -> &'static str { "máy tính" }
    pub fn cong(_us: i32) {}
    // máy tính: dùng tệp /tmp/ngu_clip.txt thay clipboard (để chạy thử)
    // máy tính: tệp sao lưu nằm ở thư mục sao_luu cạnh bản lưu; NGU_TEP=<đường dẫn> là tệp người chơi "chọn"
    static LUU: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
    pub fn luu_tep(ten: &str, noi: &str, _gui: bool) { let r = std::fs::create_dir_all("sao_luu").and_then(|_| std::fs::write(std::path::Path::new("sao_luu").join(ten), noi)); LUU.store(if r.is_ok() { 2 } else { 3 }, std::sync::atomic::Ordering::Relaxed); }
    pub fn luu_state() -> i32 { LUU.load(std::sync::atomic::Ordering::Relaxed) }
    fn tep() -> Option<String> { std::env::var("NGU_TEP").ok() }
    pub fn chon_tep() {}
    pub fn chon_state() -> i32 { match tep() { None => 3, Some(p) => if std::path::Path::new(&p).exists() { 2 } else { 4 } } }
    pub fn chon_text() -> String { tep().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default() }
    pub fn copy(t: &str) { let _ = std::fs::write("/tmp/ngu_clip.txt", t); }
    pub fn paste() -> String { std::fs::read_to_string("/tmp/ngu_clip.txt").unwrap_or_default() }
}

pub use imp::*;
