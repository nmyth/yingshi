package com.fongmi.android.tv.diagnostics;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public class DeviceReportTest {

    @Test public void aPayloadAtTheLimitIsKept() {
        assertEquals(0, DeviceReport.fit(0, 8_000));
        assertEquals(0, DeviceReport.fit(1, 8_000));
        assertEquals(0, DeviceReport.fit(0, 0));
    }

    @Test public void theFirstOversizePassDropsDecodersAndTheRetryGivesUp() {
        assertEquals(1, DeviceReport.fit(0, 8_001));
        assertEquals(2, DeviceReport.fit(1, 8_001));
        assertEquals(2, DeviceReport.fit(7, 8_001));
    }

    @Test public void megabytesKeepOneDecimalPlace() {
        assertEquals("0.0", DeviceReport.mb(0));
        assertEquals("1.0", DeviceReport.mb(1_048_576));
        assertEquals("1.5", DeviceReport.mb(1_572_864));
        assertEquals("-1.0", DeviceReport.mb(-1_048_576));
    }

    @Test public void aDecoderListStopsAtTheCap() {
        assertTrue(DeviceReport.decoderRoom(0));
        assertTrue(DeviceReport.decoderRoom(3));
        assertFalse(DeviceReport.decoderRoom(4));
        assertFalse(DeviceReport.decoderRoom(99));
    }
}
