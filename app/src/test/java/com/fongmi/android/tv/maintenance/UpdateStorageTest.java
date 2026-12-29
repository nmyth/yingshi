package com.fongmi.android.tv.maintenance;

import org.junit.Test;
import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import static org.junit.Assert.*;

public class UpdateStorageTest {
    @Test public void checksExistingDirectoryBeforeApkExists() throws Exception {
        File folder = Files.createTempDirectory("update-space").toFile();
        File apk = new File(folder,"new.apk");
        try { assertFalse(apk.exists()); assertTrue(UpdateStorage.availableFor(apk)>0); assertFalse(apk.exists()); }
        finally { folder.delete(); }
    }
    @Test public void rejectsMissingCacheDirectory() throws Exception {
        File folder = Files.createTempDirectory("missing-update").toFile();
        folder.delete();
        assertThrows(IOException.class, () -> UpdateStorage.availableFor(new File(folder,"new.apk")));
    }

    @Test public void keepsThePackageTwicePlusTheReserve() {
        assertEquals(20_000_000L, UpdateStorage.required(0));
        assertEquals(120_000_000L, UpdateStorage.required(50_000_000L));
        assertTrue(UpdateStorage.enough(120_000_000L, 50_000_000L));
        assertFalse(UpdateStorage.enough(119_999_999L, 50_000_000L));
    }

    @Test public void matchesOnlyVerifiedPackageTempFiles() {
        assertTrue(UpdateStorage.cacheFile("ysc-update-127-123456.apk"));
        assertFalse(UpdateStorage.cacheFile("ysc-update-127.apk.part"));
        assertFalse(UpdateStorage.cacheFile("other.apk"));
        assertFalse(UpdateStorage.cacheFile("ysc-update-127.apk/"));
        assertFalse(UpdateStorage.cacheFile(null));
    }

    @Test public void expiresOnlyAfterAWholeDay() {
        long now = 2_000_000_000_000L;
        assertFalse(UpdateStorage.cacheExpired(now, now - 86_400_000L));
        assertTrue(UpdateStorage.cacheExpired(now, now - 86_400_000L - 1));
        assertTrue(UpdateStorage.cacheExpired(now, 0));
        assertFalse(UpdateStorage.cacheExpired(now, now + 1));
    }
}
