package com.fongmi.android.tv.player.track;

import static org.junit.Assert.assertEquals;

import androidx.media3.common.MimeTypes;

import org.junit.Test;

public class TrackMimeTypeTest {

    @Test
    public void recognizesSubtitleExtensionsInOrder() {
        assertEquals("", TrackUtil.getSubtitleMimeType(null));
        assertEquals("", TrackUtil.getSubtitleMimeType(""));
        assertEquals(MimeTypes.TEXT_VTT, TrackUtil.getSubtitleMimeType("movie.VTT"));
        assertEquals(MimeTypes.TEXT_SSA, TrackUtil.getSubtitleMimeType("movie.ssa"));
        assertEquals(MimeTypes.TEXT_SSA, TrackUtil.getSubtitleMimeType("movie.ASS"));
        assertEquals(MimeTypes.APPLICATION_TTML, TrackUtil.getSubtitleMimeType("movie.ttml"));
        assertEquals(MimeTypes.APPLICATION_TTML, TrackUtil.getSubtitleMimeType("movie.XML"));
        assertEquals(MimeTypes.APPLICATION_TTML, TrackUtil.getSubtitleMimeType("movie.dfxp"));
        assertEquals(MimeTypes.APPLICATION_SUBRIP, TrackUtil.getSubtitleMimeType("movie.srt"));
        assertEquals(MimeTypes.APPLICATION_SUBRIP, TrackUtil.getSubtitleMimeType("movie.mkv"));
    }

    @Test
    public void pathMatchingKeepsItsExistingBoundaries() {
        assertEquals(MimeTypes.APPLICATION_SUBRIP, TrackUtil.getSubtitleMimeType("https://a/movie.vtt?token=1"));
        assertEquals(MimeTypes.APPLICATION_SUBRIP, TrackUtil.getSubtitleMimeType("folder.vtt/episode"));
    }
}
