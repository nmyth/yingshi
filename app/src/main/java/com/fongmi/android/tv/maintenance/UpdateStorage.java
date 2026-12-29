package com.fongmi.android.tv.maintenance;

import com.github.catvod.rust.RustCore;

import java.io.File;
import java.io.IOException;

public final class UpdateStorage {
    private UpdateStorage() {}
    public static long availableFor(File destination) throws IOException {
        File directory = destination.getAbsoluteFile().getParentFile();
        if (directory == null || !directory.isDirectory()) throw new IOException("更新缓存目录不可用");
        // statvfs on a not-yet-created APK returns zero on Android. Query its directory.
        return directory.getUsableSpace();
    }

    public static long required(long size) {
        long rust = RustCore.storageRequired(size);
        return rust >= 0 ? rust : requiredJava(size);
    }

    public static boolean enough(long available, long size) {
        int rust = RustCore.storageEnough(available, size);
        return rust >= 0 ? rust == 1 : available >= requiredJava(size);
    }

    public static boolean cacheFile(String name) {
        int rust = RustCore.storageCacheFile(name);
        return rust >= 0 ? rust == 1 : name != null && name.startsWith("ysc-update-") && name.endsWith(".apk");
    }

    public static boolean cacheExpired(long now, long modified) {
        int rust = RustCore.storageCacheExpired(now, modified);
        return rust >= 0 ? rust == 1 : now - modified > 86_400_000L;
    }

    private static long requiredJava(long size) {
        return size * 2 + 20_000_000L;
    }
}
