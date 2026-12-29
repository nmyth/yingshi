package com.fongmi.android.tv.maintenance;

import com.fongmi.android.tv.BuildConfig;
import org.junit.Test;

import java.io.IOException;

import static org.junit.Assert.*;

public class MaintenanceHttpTest {
    @Test public void acceptsHttpsAlwaysAndLoopbackWhileDebugging() throws Exception {
        assertEquals("example.com", MaintenanceHttp.validate("https://example.com/log").host());
        if (!BuildConfig.DEBUG) return;
        assertEquals("127.0.0.1", MaintenanceHttp.validate("http://127.0.0.1:8080/log").host());
        assertEquals("localhost", MaintenanceHttp.validate("http://localhost/log").host());
        assertEquals("10.0.2.2", MaintenanceHttp.validate("http://10.0.2.2:8080/log").host());
    }

    @Test public void rejectsInsecureRemoteAndCredentials() {
        for (String url : new String[]{"http://example.com/log", "ftp://example.com/log",
                "https://user:pass@example.com/log", "http://user@127.0.0.1/log", null, "not a url"})
            assertThrows(url, IOException.class, () -> MaintenanceHttp.validate(url));
    }

    @Test public void aChunkIsRefusedOnlyWhenItCrossesTheCap() {
        assertFalse(MaintenanceHttp.readOverBudget(0, 1_000, 1_000));
        assertFalse(MaintenanceHttp.readOverBudget(999, 1, 1_000));
        assertTrue(MaintenanceHttp.readOverBudget(1_000, 1, 1_000));
        assertTrue(MaintenanceHttp.readOverBudget(0, 4_097, 4_096));
        assertFalse(MaintenanceHttp.readOverBudget(Integer.MAX_VALUE, 0, Integer.MAX_VALUE));
        assertTrue(MaintenanceHttp.readOverBudget(Integer.MAX_VALUE, 1, Integer.MAX_VALUE));
    }
}
