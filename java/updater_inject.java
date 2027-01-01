// Phần Java chèn vào MainActivity: thư mục lưu game, kiểm tra và tải bản cập nhật, mở trình cài Android, sao lưu ra tệp

//% IMPORTS
import android.app.DownloadManager;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.database.Cursor;
import android.net.Uri;
import android.provider.Settings;
import android.view.Display;
import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;
//% END

//% MAIN_ACTIVITY_BODY
    private volatile String ngVersionJson = "";
    private volatile int ngVersionState = 0; // 0 chưa kiểm tra, 1 đang kiểm tra, 2 xong, 3 lỗi
    private volatile long ngDownloadId = -1;

    public void ngCopy(final String t) {
        runOnUiThread(new Runnable() { public void run() {
            try { ((ClipboardManager) getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("ma", t)); } catch (Throwable e) {}
        }});
    }
    private volatile String ngClip = "";
    public String ngPaste() {
        runOnUiThread(new Runnable() { public void run() {
            try { ClipboardManager c = (ClipboardManager) getSystemService(CLIPBOARD_SERVICE); ClipData d = c.getPrimaryClip(); ngClip = (d != null && d.getItemCount() > 0) ? String.valueOf(d.getItemAt(0).coerceToText(MainActivity.this)) : ""; } catch (Throwable e) { ngClip = ""; }
        }});
        return ngClip;
    }

    public String ngFilesDir() {
        try { return getFilesDir().getAbsolutePath(); } catch (Throwable e) { return ""; }
    }

    public int ngVersionCode() {
        try { return getPackageManager().getPackageInfo(getPackageName(), 0).versionCode; } catch (Throwable e) { return 0; }
    }

    public void ngCheckUpdate(final String url) {
        if (ngVersionState == 1) return;
        ngVersionState = 1;
        new Thread(new Runnable() {
            public void run() {
                try {
                    HttpURLConnection c = (HttpURLConnection) new URL(url + "?t=" + System.currentTimeMillis()).openConnection();
                    c.setConnectTimeout(10000);
                    c.setReadTimeout(10000);
                    c.setUseCaches(false);
                    BufferedReader r = new BufferedReader(new InputStreamReader(c.getInputStream(), "UTF-8"));
                    StringBuilder sb = new StringBuilder();
                    String l;
                    while ((l = r.readLine()) != null) sb.append(l).append('\n');
                    r.close();
                    ngVersionJson = sb.toString();
                    ngVersionState = 2;
                } catch (Throwable e) {
                    ngVersionState = 3;
                }
            }
        }).start();
    }

    public int ngCheckState() { return ngVersionState; }
    public String ngVersionText() { return ngVersionJson; }

    public boolean ngCanInstall() {
        try {
            if (Build.VERSION.SDK_INT >= 26) return getPackageManager().canRequestPackageInstalls();
            return true;
        } catch (Throwable e) { return true; }
    }

    public void ngOpenInstallSettings() {
        runOnUiThread(new Runnable() {
            public void run() {
                try {
                    startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + getPackageName())));
                } catch (Throwable e) {
                    try { startActivity(new Intent(Settings.ACTION_SECURITY_SETTINGS)); } catch (Throwable e2) {}
                }
            }
        });
    }

    public boolean ngDownload(String url, String name) {
        try {
            File old = new File(getExternalFilesDir(null), name);
            if (old.exists()) old.delete();
            DownloadManager dm = (DownloadManager) getSystemService(Context.DOWNLOAD_SERVICE);
            DownloadManager.Request req = new DownloadManager.Request(Uri.parse(url));
            req.setTitle("Đệ Nhất Ngư Tông");
            req.setDescription("Đang tải bản cập nhật");
            req.setMimeType("application/vnd.android.package-archive");
            req.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE);
            req.setDestinationInExternalFilesDir(this, null, name);
            ngDownloadId = dm.enqueue(req);
            return true;
        } catch (Throwable e) {
            ngDownloadId = -1;
            return false;
        }
    }

    // -1: chưa tải, 0..100: phần trăm, 200: xong, -2: lỗi
    public int ngDownloadProgress() {
        if (ngDownloadId < 0) return -1;
        Cursor c = null;
        try {
            DownloadManager dm = (DownloadManager) getSystemService(Context.DOWNLOAD_SERVICE);
            c = dm.query(new DownloadManager.Query().setFilterById(ngDownloadId));
            if (c == null || !c.moveToFirst()) return -2;
            int st = c.getInt(c.getColumnIndex(DownloadManager.COLUMN_STATUS));
            if (st == DownloadManager.STATUS_SUCCESSFUL) return 200;
            if (st == DownloadManager.STATUS_FAILED) return -2;
            long done = c.getLong(c.getColumnIndex(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR));
            long total = c.getLong(c.getColumnIndex(DownloadManager.COLUMN_TOTAL_SIZE_BYTES));
            if (total <= 0) return 0;
            return (int) Math.min(99, done * 100 / total);
        } catch (Throwable e) {
            return -2;
        } finally {
            if (c != null) c.close();
        }
    }

    public boolean ngInstall() {
        try {
            DownloadManager dm = (DownloadManager) getSystemService(Context.DOWNLOAD_SERVICE);
            final Uri uri = dm.getUriForDownloadedFile(ngDownloadId);
            if (uri == null) return false;
            runOnUiThread(new Runnable() {
                public void run() {
                    try {
                        Intent i = new Intent(Intent.ACTION_VIEW);
                        i.setDataAndType(uri, "application/vnd.android.package-archive");
                        i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_ACTIVITY_NEW_TASK);
                        startActivity(i);
                    } catch (Throwable e) {}
                }
            });
            return true;
        } catch (Throwable e) {
            return false;
        }
    }

    // Màn hình: xin chế độ có tần số quét cao nhất ở đúng độ phân giải đang dùng. Không xin thì hệ thống tự hạ xuống 60 hoặc 90 Hz.
    private volatile float ngMaxHz = 60f;
    private void ngTanSo() {
        try {
            Display d = getWindowManager().getDefaultDisplay();
            Display.Mode cur = d.getMode();
            Display.Mode best = cur;
            for (Display.Mode m : d.getSupportedModes()) {
                if (m.getPhysicalWidth() == cur.getPhysicalWidth() && m.getPhysicalHeight() == cur.getPhysicalHeight() && m.getRefreshRate() > best.getRefreshRate()) best = m;
            }
            ngMaxHz = best.getRefreshRate();
            LayoutParams p = getWindow().getAttributes();
            p.preferredDisplayModeId = best.getModeId();
            getWindow().setAttributes(p);
        } catch (Throwable e) {}
    }
    private void ngNhipHinh(SurfaceHolder h) {
        try { if (Build.VERSION.SDK_INT >= 30) h.getSurface().setFrameRate(ngMaxHz, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT); } catch (Throwable e) {}
    }
    public int ngHz() {
        try { return Math.round(getWindowManager().getDefaultDisplay().getRefreshRate()); } catch (Throwable e) { return 0; }
    }
    public int ngHzMax() { return Math.round(ngMaxHz); }

    // gọi từ luồng vẽ. tid: số hiệu luồng, us: thời gian làm việc của khung hình (micro giây). Trả về 1 nếu máy nhận.
    private NgNhip ngNhip = null;
    private boolean ngNhipTat = false;
    public int ngCong(int tid, int us) {
        if (ngNhipTat) return 0;
        try {
            if (ngNhip == null) {
                try { android.os.Process.setThreadPriority(tid, -8); } catch (Throwable e) {}
                if (Build.VERSION.SDK_INT < 31) { ngNhipTat = true; return 0; }
                ngNhip = new NgNhip(this, tid, (long) (0.5e9 / Math.max(60f, ngMaxHz)));
            }
            if (!ngNhip.bao(us * 1000L)) { ngNhipTat = true; return 0; }
            return 1;
        } catch (Throwable e) { ngNhipTat = true; return 0; }
    }
    // để riêng một lớp: máy Android cũ không có PerformanceHintManager thì lớp này không bao giờ được nạp
    static class NgNhip {
        private final android.os.PerformanceHintManager.Session s;
        NgNhip(Context c, int tid, long dich) {
            android.os.PerformanceHintManager m = (android.os.PerformanceHintManager) c.getSystemService(android.os.PerformanceHintManager.class);
            s = m == null ? null : m.createHintSession(new int[]{tid}, dich);
        }
        boolean bao(long ns) { if (s == null) return false; s.reportActualWorkDuration(Math.max(1L, ns)); return true; }
    }

    // ---- Sao lưu ra Tải xuống/DeNhatNguTong (Android 10 trở lên, không cần xin quyền). Gỡ game thì tệp vẫn còn.
    private volatile int ngLuuTt = 0;       // 0 chưa ghi, 1 đang ghi, 2 xong, 3 lỗi, 4 máy không hỗ trợ
    private volatile int ngTepTt = 0;       // 0 chưa chọn, 1 đang chọn, 2 đọc xong, 3 người chơi bỏ, 4 lỗi
    private volatile String ngTepNoi = "";
    public int ngLuuState() { return ngLuuTt; }
    public int ngTepState() { return ngTepTt; }
    public String ngTepText() { return ngTepNoi; }

    // ghi đè tệp ten; gui: ghi xong thì mở khung gửi sang ứng dụng khác
    public void ngLuuTep(final String ten, final String noi, final boolean gui) {
        if (Build.VERSION.SDK_INT < 29) { ngLuuTt = 4; return; }
        ngLuuTt = 1;
        new Thread(new Runnable() { public void run() {
            try {
                final Uri u = NgTep.ghi(MainActivity.this, ten, noi);
                ngLuuTt = u == null ? 3 : 2;
                if (u == null || !gui) return;
                runOnUiThread(new Runnable() { public void run() {
                    try {
                        Intent i = new Intent(Intent.ACTION_SEND);
                        i.setType("text/plain");
                        i.putExtra(Intent.EXTRA_STREAM, u);
                        i.setClipData(ClipData.newRawUri("sao luu", u));
                        i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                        startActivity(Intent.createChooser(i, "Gửi bản sao lưu"));
                    } catch (Throwable e) { ngLuuTt = 3; }
                }});
            } catch (Throwable e) { ngLuuTt = 3; }
        }}).start();
    }
    // mở trình chọn tệp của máy
    public void ngChonTep() {
        ngTepTt = 1; ngTepNoi = "";
        runOnUiThread(new Runnable() { public void run() {
            try {
                Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                i.addCategory(Intent.CATEGORY_OPENABLE);
                i.setType("*/*");
                startActivityForResult(i, NG_CHON_TEP);
            } catch (Throwable e) { ngTepTt = 4; }
        }});
    }
    private static final int NG_CHON_TEP = 7719;
    private void ngDocTep(final Uri u) {
        if (u == null) { ngTepTt = 3; return; }
        new Thread(new Runnable() { public void run() {
            java.io.InputStream in = null;
            try {
                in = getContentResolver().openInputStream(u);
                java.io.ByteArrayOutputStream o = new java.io.ByteArrayOutputStream();
                byte[] b = new byte[65536];
                int n;
                while ((n = in.read(b)) > 0) { o.write(b, 0, n); if (o.size() > 8000000) throw new Exception("lon qua"); }
                ngTepNoi = o.toString("UTF-8");
                ngTepTt = 2;
            } catch (Throwable e) { ngTepTt = 4; } finally { try { if (in != null) in.close(); } catch (Throwable e) {} }
        }}).start();
    }
    // để riêng một lớp: máy Android cũ không có MediaStore.Downloads thì lớp này không bao giờ được nạp
    static class NgTep {
        static Uri ghi(Context c, String ten, String noi) {
            android.content.ContentResolver r = c.getContentResolver();
            android.content.SharedPreferences p = c.getSharedPreferences("ng_sao_luu", 0);
            String cu = p.getString(ten, "");
            if (cu.length() > 0) { Uri u = Uri.parse(cu); if (viet(r, u, noi)) return u; }
            android.content.ContentValues v = new android.content.ContentValues();
            v.put(android.provider.MediaStore.MediaColumns.DISPLAY_NAME, ten);
            v.put(android.provider.MediaStore.MediaColumns.MIME_TYPE, "text/plain");
            v.put(android.provider.MediaStore.MediaColumns.RELATIVE_PATH, android.os.Environment.DIRECTORY_DOWNLOADS + "/DeNhatNguTong");
            Uri u = r.insert(android.provider.MediaStore.Downloads.EXTERNAL_CONTENT_URI, v);
            if (u == null || !viet(r, u, noi)) return null;
            p.edit().putString(ten, u.toString()).apply();
            return u;
        }
        // người chơi xóa tệp cũ thì mở sẽ lỗi, trả về false để tạo tệp mới
        private static boolean viet(android.content.ContentResolver r, Uri u, String noi) {
            java.io.OutputStream o = null;
            try { o = r.openOutputStream(u, "wt"); if (o == null) return false; o.write(noi.getBytes("UTF-8")); o.flush(); return true; }
            catch (Throwable e) { return false; } finally { try { if (o != null) o.close(); } catch (Throwable e) {} }
        }
    }

    private android.os.Vibrator ngMayRung;
    /** rung một nhịp, độ mạnh 1..255; máy không chỉnh được độ mạnh thì rung mặc định */
    public void ngRung(int ms, int manh) {
        try {
            if (ngMayRung == null) ngMayRung = (android.os.Vibrator) getSystemService(Context.VIBRATOR_SERVICE);
            if (ngMayRung == null || !ngMayRung.hasVibrator()) return;
            if (Build.VERSION.SDK_INT >= 26) ngMayRung.vibrate(android.os.VibrationEffect.createOneShot(ms, ngMayRung.hasAmplitudeControl() ? Math.max(1, Math.min(255, manh)) : android.os.VibrationEffect.DEFAULT_AMPLITUDE));
            else ngMayRung.vibrate(ms);
        } catch (Throwable e) { }
    }
    public void ngOpenUrl(final String url) {
        runOnUiThread(new Runnable() {
            public void run() {
                try {
                    Intent i = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
                    i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                    startActivity(i);
                } catch (Throwable e) {}
            }
        });
    }
//% END

//% MAIN_ACTIVITY_ON_CREATE
        ngTanSo();
        view.getHolder().addCallback(new SurfaceHolder.Callback() {
            public void surfaceCreated(SurfaceHolder h) {}
            public void surfaceDestroyed(SurfaceHolder h) {}
            public void surfaceChanged(SurfaceHolder h, int f, int w, int c) { ngNhipHinh(h); }
        });
//% END

//% MAIN_ACTIVITY_ON_ACTIVITY_RESULT
        if (requestCode == NG_CHON_TEP) ngDocTep(resultCode == RESULT_OK && data != null ? data.getData() : null);
//% END
