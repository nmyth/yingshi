package com.fongmi.android.tv.db;

import android.Manifest;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Environment;

import androidx.core.content.ContextCompat;
import androidx.fragment.app.FragmentActivity;

import com.fongmi.android.tv.App;
import com.fongmi.android.tv.bean.Backup;
import com.fongmi.android.tv.diagnostics.DiagnosticLog;
import com.fongmi.android.tv.utils.FileUtil;
import com.fongmi.android.tv.utils.PermissionUtil;
import com.github.catvod.utils.Prefers;

import java.io.File;
import java.util.List;

/**
 * One-time import of the data the old package left behind. Android gives a
 * different package no access to the old app's private files, but the old app
 * writes a full Backup to the shared TV/backup folder on every Home exit. That
 * backup is the migration source; the old package stays installed and keeps its
 * own data.
 */
public final class LegacyMigration {

    private static final String OLD_PACKAGE = "com.yingshicang.player";
    private static final String DONE = "legacy_migration." + OLD_PACKAGE;
    private static final String ASKED = DONE + ".asked";

    private LegacyMigration() {
    }

    public static boolean needed() {
        if (Prefers.getBoolean(DONE, false)) return false;
        if (!installed(OLD_PACKAGE)) return false;
        return AppDatabase.get().getConfigDao().findAll().isEmpty();
    }

    /** Returns the number of imported configs; 0 means nothing was imported. */
    public static int importNow() {
        if (!needed() || !canReadBackups()) return 0;
        List<File> files = BackupManager.getFiles();
        // Keep waiting for a backup instead of giving up: the user may open the
        // old app once more. The permission prompt itself is asked only once.
        if (files.isEmpty()) return 0;
        Backup backup = Backup.objectFrom(FileUtil.readGzip(files.get(0)));
        if (backup.getConfig().isEmpty()) return 0;
        backup.restore();
        markDone();
        DiagnosticLog.write(App.get(), "legacy_migration", "configs=" + backup.getConfig().size());
        return backup.getConfig().size();
    }

    public static void requestPermissionOnce(FragmentActivity activity, Runnable onGranted) {
        if (!needed() || Prefers.getBoolean(ASKED, false)) return;
        Prefers.put(ASKED, true);
        PermissionUtil.requestFile(activity, granted -> {
            if (granted) onGranted.run();
        });
    }

    private static void markDone() {
        Prefers.put(DONE, true);
    }

    private static boolean installed(String packageName) {
        try {
            App.get().getPackageManager().getPackageInfo(packageName, 0);
            return true;
        } catch (PackageManager.NameNotFoundException ignored) {
            return false;
        }
    }

    private static boolean canReadBackups() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) return Environment.isExternalStorageManager();
        return ContextCompat.checkSelfPermission(App.get(), Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED;
    }
}
