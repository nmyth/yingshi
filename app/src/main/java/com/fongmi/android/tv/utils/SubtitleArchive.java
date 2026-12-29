package com.fongmi.android.tv.utils;

import com.github.catvod.utils.Crypto;
import com.github.catvod.utils.Path;
import com.github.catvod.rust.RustCore;
import com.github.catvod.utils.Json;
import com.google.gson.JsonObject;

import java.io.File;
import java.nio.file.Files;
import java.util.Collections;
import java.util.List;
import java.util.Locale;

public final class SubtitleArchive {

    private static final String ZIP = ".zip";
    private static final String CACHE_DIR = "subtitle/";
    private static final int MAX_ENTRIES = 256;
    private static final long MAX_DOWNLOAD_BYTES = 32L * 1024 * 1024;
    private static final long MAX_EXTRACTED_BYTES = 128L * 1024 * 1024;
    private static final String[] EXTENSIONS = {".srt", ".ass", ".ssa", ".vtt", ".ttml", ".xml", ".dfxp"};

    public static boolean isZip(String name, String url) {
        return plan(name, url).zip();
    }

    public static boolean isSupported(String name, String url) {
        return plan(name, url).supported();
    }

    public static File getDir(String url) {
        return Path.cache(CACHE_DIR + getKey(url));
    }

    public static Download createDownload(String name, String url) {
        return Download.create(url, getFile(name, url)).maxBytes(MAX_DOWNLOAD_BYTES);
    }

    public static List<File> unzip(File archive, File dir) {
        Path.clear(dir);
        if (!FileUtil.zipDecompress(archive, dir, MAX_ENTRIES, MAX_EXTRACTED_BYTES)) Path.clear(dir);
        return findSubtitles(dir);
    }

    private static List<File> findSubtitles(File dir) {
        try (var paths = Files.walk(dir.toPath())) {
            return paths.map(java.nio.file.Path::toFile).filter(File::isFile).filter(SubtitleArchive::isSubtitle).toList();
        } catch (Exception e) {
            return Collections.emptyList();
        }
    }

    private static String getKey(String url) {
        return Crypto.md5(url);
    }

    private static File getFile(String name, String url) {
        Plan plan = plan(name, url);
        return Path.cache(CACHE_DIR + getKey(url) + plan.extension());
    }

    private static Plan plan(String name, String url) {
        String rust = RustCore.subtitlePlan(name, url);
        if (rust != null) {
            try {
                JsonObject data = Json.parse(rust).getAsJsonObject();
                return new Plan(data.get("zip").getAsBoolean(), data.get("supported").getAsBoolean(), data.get("extension").getAsString());
            } catch (RuntimeException ignored) {
            }
        }
        return planJava(name, url);
    }

    private static Plan planJava(String name, String url) {
        boolean zip = hasExtension(name, ZIP) || hasExtension(url, ZIP);
        boolean supported = isSubtitle(name) || isSubtitle(url) || zip;
        return new Plan(zip, supported, zip ? ZIP : getSubtitleExtensionJava(name, url));
    }

    private static String getSubtitleExtensionJava(String name, String url) {
        for (String extension : EXTENSIONS) if (hasExtension(name, extension)) return extension;
        for (String extension : EXTENSIONS) if (hasExtension(url, extension)) return extension;
        return "";
    }

    private static boolean isSubtitle(File file) {
        return isSubtitle(file.getName());
    }

    private static boolean isSubtitle(String text) {
        for (String extension : EXTENSIONS) if (hasExtension(text, extension)) return true;
        return false;
    }

    private static boolean hasExtension(String text, String extension) {
        if (text == null || text.isEmpty()) return false;
        String lower = text.trim().toLowerCase(Locale.ROOT);
        if (lower.contains("://")) lower = stripUrlSuffix(lower);
        return lower.endsWith(extension);
    }

    private static String stripUrlSuffix(String url) {
        if (url == null || url.isEmpty()) return "";
        int query = url.indexOf('?');
        int fragment = url.indexOf('#');
        int end = query < 0 ? url.length() : query;
        if (fragment >= 0) end = Math.min(end, fragment);
        return url.substring(0, end);
    }

    private record Plan(boolean zip, boolean supported, String extension) {
    }
}
