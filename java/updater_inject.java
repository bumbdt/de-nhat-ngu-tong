// Phần Java chèn vào MainActivity: thư mục lưu game, kiểm tra và tải bản cập nhật, mở trình cài Android

//% IMPORTS
import android.app.DownloadManager;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.database.Cursor;
import android.net.Uri;
import android.provider.Settings;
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
