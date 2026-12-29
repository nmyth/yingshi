package com.github.catvod.rust;

import com.google.gson.Gson;

/** Thin bridge to the Rust core. Every call is best-effort; a missing library must not break the app. */
public final class RustCore {

    public static final int PROXY_UNAVAILABLE = -2;

    /** Plugin kind as routed by BaseLoader; -1 means Java must decide. */
    public static final int PLUGIN_PY = 0;
    public static final int PLUGIN_JS = 1;
    public static final int PLUGIN_CSP = 2;
    public static final int PLUGIN_NONE = 3;

    /** Where a plugin package is read from; -1 means Java must decide. */
    public static final int SOURCE_HTTP = 0;
    public static final int SOURCE_FILE = 1;
    public static final int SOURCE_OTHER = 2;

    /** The episode matcher is unavailable; the caller must match the episode itself. */
    public static final int EPISODE_UNAVAILABLE = -2;
    public static final String NET_TRACE_FALLBACK = "\u0000";

    public static final int SUBTITLE_MIME_EMPTY = 0;
    public static final int SUBTITLE_MIME_VTT = 1;
    public static final int SUBTITLE_MIME_SSA = 2;
    public static final int SUBTITLE_MIME_TTML = 3;
    public static final int SUBTITLE_MIME_SUBRIP = 4;

    private static final boolean LOADED;

    static {
        boolean loaded;
        try {
            System.loadLibrary("ysc_core");
            loaded = true;
        } catch (Throwable ignored) {
            loaded = false;
        }
        LOADED = loaded;
    }

    private RustCore() {
    }

    public static boolean available() {
        return LOADED;
    }

    public static String version() {
        if (!LOADED) return "unavailable";
        try {
            return nativeVersion();
        } catch (Throwable error) {
            return "error: " + error.getClass().getSimpleName();
        }
    }

    /** Returns the summary JSON or an error document; never throws. */
    public static String parseConfig(String json) {
        if (!LOADED) return "{\"ok\":false,\"error\":\"unavailable\"}";
        try {
            return nativeParseConfig(json);
        } catch (Throwable error) {
            return "{\"ok\":false,\"error\":\"" + error.getClass().getSimpleName() + "\"}";
        }
    }

    /** Returns the track facts JSON or an error document; never throws. */
    public static String detectHdr(String json) {
        if (!LOADED) return "{\"ok\":false,\"error\":\"unavailable\"}";
        try {
            return nativeDetectHdr(json);
        } catch (Throwable error) {
            return "{\"ok\":false,\"error\":\"" + error.getClass().getSimpleName() + "\"}";
        }
    }

    /** Returns the resolved URL, or null so the caller can use its Java fallback. */
    public static String resolveUrl(String base, String reference) {
        if (!LOADED) return null;
        try {
            return nativeResolveUrl(base == null ? "" : base, reference == null ? "" : reference);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the matching rule index, -1 for no match, or -2 when the Java fallback is required. */
    public static int findProxy(String host, String rulesJson) {
        if (!LOADED) return PROXY_UNAVAILABLE;
        try {
            return nativeFindProxy(host == null ? "" : host, rulesJson == null ? "[]" : rulesJson);
        } catch (Throwable error) {
            return PROXY_UNAVAILABLE;
        }
    }

    /** Returns the mapped hostname, or null so the caller can use its Java fallback. */
    public static String resolveDns(String host, String rulesJson) {
        if (!LOADED) return null;
        try {
            return nativeResolveDns(host == null ? "" : host, rulesJson == null ? "[]" : rulesJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns matching rule indices, or null so the caller can use its Java fallback. */
    public static int[] findHeaders(String host, String rulesJson) {
        if (!LOADED) return null;
        try {
            String json = nativeFindHeaders(host == null ? "" : host, rulesJson == null ? "[]" : rulesJson);
            return json == null ? null : new Gson().fromJson(json, int[].class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns userInfo for a proxy endpoint, or null so the caller can use its Java fallback. */
    public static String findUserInfo(String host, String scheme, String endpointsJson) {
        if (!LOADED) return null;
        try {
            return nativeFindUserInfo(host == null ? "" : host, scheme == null ? "" : scheme, endpointsJson == null ? "[]" : endpointsJson);
        } catch (Throwable error) {
            return null;
        }
    }

    public static final class RedirectAction {
        public boolean follow;
        public boolean toGet;
        public boolean dropAuthorization;
    }

    /** Returns the redirect policy, or null so the caller can use its Java fallback. */
    public static RedirectAction redirectAction(String inputJson) {
        if (!LOADED) return null;
        try {
            String json = nativeRedirectAction(inputJson == null ? "{}" : inputJson);
            return json == null ? null : new Gson().fromJson(json, RedirectAction.class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the quality rank, or -1 so the caller can use its Java matcher. */
    public static int qualityRank(String label) {
        if (!LOADED) return -1;
        try {
            return nativeQualityRank(label == null ? "" : label);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns the preferred quality position, or -1 so the caller can rank the labels itself. */
    public static int highestQuality(String labelsJson, int sourceDefault) {
        if (!LOADED) return -1;
        try {
            return nativeHighestQuality(labelsJson == null ? "[]" : labelsJson, sourceDefault);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns the next usable line index, -1 for none, or -2 when the caller must choose itself. */
    public static int nextLine(String inputJson) {
        if (!LOADED) return -2;
        try {
            return nativeNextLine(inputJson == null ? "{}" : inputJson);
        } catch (Throwable error) {
            return -2;
        }
    }

    public static final class RetryOutcome {
        public boolean allowed;
        public int used;
        public long readyAt;
        public boolean reset;
    }

    /** Returns the retry decision, or null so the caller can run its Java budget. */
    public static RetryOutcome retryTake(String inputJson) {
        if (!LOADED) return null;
        try {
            String json = nativeRetryTake(inputJson == null ? "{}" : inputJson);
            return json == null ? null : new Gson().fromJson(json, RetryOutcome.class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the first READY timestamp, or -1 so the caller can keep its current value. */
    public static long retryReady(long readyAt, long now) {
        if (!LOADED) return -1;
        try {
            return nativeRetryReady(readyAt, now);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static final class SkipWindow {
        public long openingMs;
        public long endingMs;
    }

    /** Returns the normalized skip window, or null so the caller can use its Java policy. */
    public static SkipWindow skipNormalize(long openingMs, long endingMs, long durationMs) {
        if (!LOADED) return null;
        try {
            String json = nativeSkipNormalize(openingMs, endingMs, durationMs);
            return json == null ? null : new Gson().fromJson(json, SkipWindow.class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the clamped start position, or -1 so the caller can use its Java policy. */
    public static long skipStart(long positionMs, long openingMs, long endingMs, long durationMs) {
        if (!LOADED) return -1;
        try {
            return nativeSkipStart(positionMs, openingMs, endingMs, durationMs);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns 1 to advance, 0 to stay, or -1 so the caller can use its Java policy. */
    public static int skipAdvance(long positionMs, long durationMs, long openingMs, long endingMs) {
        if (!LOADED) return -1;
        try {
            return nativeSkipAdvance(positionMs, durationMs, openingMs, endingMs);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns 1 when skip times belong to the playing line, 0 when not, -1 when Java must decide. */
    public static int historyIsSkipLine(String skipFlag, String vodFlag) {
        if (!LOADED) return -1;
        try {
            return nativeHistoryIsSkipLine(skipFlag, vodFlag);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns 1 when skip times may carry to the merge target, 0 when not, -1 on fallback. */
    public static int historyCarrySkip(String skipFlag, String sourceSite, String targetSite, long opening, long ending) {
        if (!LOADED) return -1;
        try {
            return nativeHistoryCarrySkip(skipFlag, sourceSite, targetSite, opening, ending);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns 1 when two history rows should merge, 0 when not, -1 on fallback. */
    public static int historyShouldMerge(String currentKey, long currentDuration, String otherKey, long otherDuration, boolean force) {
        if (!LOADED) return -1;
        try {
            return nativeHistoryShouldMerge(currentKey, currentDuration, otherKey, otherDuration, force);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns 1 when progress is saveable, 0 when not, -1 on fallback. */
    public static int historyCanSave(long position, long duration) {
        if (!LOADED) return -1;
        try {
            return nativeHistoryCanSave(position, duration);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns 1 when a scheduled progress save is due, 0 when throttled, -1 on fallback. */
    public static int historyCanScheduleSave(long now, long saveTime) {
        if (!LOADED) return -1;
        try {
            return nativeHistoryCanScheduleSave(now, saveTime);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns 1 when a cached detail record is usable, 0 when stale, -1 on fallback. */
    public static int cacheValid(int savedVersion, int expectedVersion, long savedAt, long now, long ttlMs,
                                 boolean configMatches, boolean keyMatches, boolean idMatches) {
        if (!LOADED) return -1;
        try {
            return nativeCacheValid(savedVersion, expectedVersion, savedAt, now, ttlMs,
                    configMatches, keyMatches, idMatches);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns how many old cache files should be deleted, or -1 on fallback. */
    public static int cachePruneExcess(int total, int maxTitles) {
        if (!LOADED) return -1;
        try {
            return nativeCachePruneExcess(total, maxTitles);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static long pluginMissingKeepMs() {
        if (!LOADED) return 30L * 24 * 60 * 60 * 1000;
        try {
            return nativePluginMissingKeepMs();
        } catch (Throwable error) {
            return 30L * 24 * 60 * 60 * 1000;
        }
    }

    public static long pluginLethalKeepMs() {
        if (!LOADED) return 3L * 24 * 60 * 60 * 1000;
        try {
            return nativePluginLethalKeepMs();
        } catch (Throwable error) {
            return 3L * 24 * 60 * 60 * 1000;
        }
    }

    public static long jarVerifiedKeepMs() {
        if (!LOADED) return 24L * 60 * 60 * 1000;
        try {
            return nativeJarVerifiedKeepMs();
        } catch (Throwable error) {
            return 24L * 60 * 60 * 1000;
        }
    }

    public static int pluginMissingMax() {
        if (!LOADED) return 1024;
        try {
            return nativePluginMissingMax();
        } catch (Throwable error) {
            return 1024;
        }
    }

    public static int pluginLethalMax() {
        if (!LOADED) return 64;
        try {
            return nativePluginLethalMax();
        } catch (Throwable error) {
            return 64;
        }
    }

    /** 1 when fresh, 0 when stale or dated ahead, -1 for a Java fallback. */
    public static int pluginCacheFresh(long storedAt, long now, long keepMs) {
        if (!LOADED) return -1;
        try {
            return nativePluginCacheFresh(storedAt, now, keepMs);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Number of oldest entries to evict, or -1 for a Java fallback. */
    public static int pluginCacheEvictions(int total, int maxEntries) {
        if (!LOADED) return -1;
        try {
            return nativePluginCacheEvictions(total, maxEntries);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static final class JarSpec {
        public String address;
        public String declared;
    }

    /** Returns the plugin kind, or -1 so the caller can route the API itself. */
    public static int pluginKind(String api) {
        if (!LOADED) return -1;
        try {
            return nativePluginKind(api == null ? "" : api);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a dex magic header, 0 when not, -1 for a Java fallback. */
    public static int dexHeader(byte[] header) {
        if (!LOADED || header == null) return -1;
        try {
            return nativeDexHeader(header);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns the diagnostic API label, or null so the caller can build it itself. */
    public static String pluginApiLabel(String api) {
        if (!LOADED) return null;
        try {
            return nativePluginApiLabel(api == null ? "" : api);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the parsed JAR address/checksum, or null so the caller can split it itself. */
    public static JarSpec jarSpec(String spec) {
        if (!LOADED) return null;
        try {
            String json = nativeJarSpec(spec == null ? "" : spec);
            return json == null ? null : new Gson().fromJson(json, JarSpec.class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns 1 for a valid 32-digit hex checksum, 0 when invalid, -1 on fallback. */
    public static int checksumValid(String text) {
        if (!LOADED) return -1;
        try {
            return nativeChecksumValid(text == null ? "" : text);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns the spider class name for a `csp_` API, or null so the caller can split it itself. */
    public static String spiderClass(String api) {
        if (!LOADED) return null;
        try {
            return nativeSpiderClass(api == null ? "" : api);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the short crash-trail key (at most eight characters), or null on fallback. */
    public static String shortKey(String key) {
        if (!LOADED) return null;
        try {
            return nativeShortKey(key == null ? "" : key);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the JAR source kind, or -1 on fallback. */
    public static int jarSource(String address) {
        if (!LOADED) return -1;
        try {
            return nativeJarSource(address == null ? "" : address);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns 1 when the detail names a plugin ABI mismatch, 0 when not, -1 on fallback. */
    public static int pluginAbiMismatch(String detail) {
        if (!LOADED) return -1;
        try {
            return nativePluginAbiMismatch(detail == null ? "" : detail);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns the sanitized JavaScript failure description, or null on fallback. */
    public static String jsFailure(String message) {
        if (!LOADED) return null;
        try {
            return nativeJsFailure(message == null ? "" : message);
        } catch (Throwable error) {
            return null;
        }
    }

    public static final class VodFlag {
        public String flag;
        public String url;
    }

    public static final class EpisodeEntry {
        public String name;
        public String url;
    }

    /** Returns the declared play lines, or null so the caller can split them itself. */
    public static VodFlag[] vodFlags(String playFrom, String playUrl) {
        if (!LOADED) return null;
        try {
            String json = nativeVodFlags(playFrom == null ? "" : playFrom, playUrl == null ? "" : playUrl);
            return json == null ? null : new Gson().fromJson(json, VodFlag[].class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns one line's episodes, or null so the caller can split them itself. */
    public static EpisodeEntry[] episodeEntries(String urls) {
        if (!LOADED) return null;
        try {
            String json = nativeEpisodeEntries(urls == null ? "" : urls);
            return json == null ? null : new Gson().fromJson(json, EpisodeEntry[].class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the chosen episode index, -1 for none, or -2 so the caller can match it itself. */
    public static int episodeSelect(String[] names, int[] numbers, String remarks, boolean nearest) {
        if (!LOADED || names == null || numbers == null || names.length != numbers.length) return EPISODE_UNAVAILABLE;
        try {
            Gson gson = new Gson();
            return nativeEpisodeSelect(gson.toJson(names), gson.toJson(numbers), remarks == null ? "" : remarks, nearest);
        } catch (Throwable error) {
            return EPISODE_UNAVAILABLE;
        }
    }

    public static final class MergeStep {
        public Integer kept;
        public Integer fresh;
        public String url;
    }

    public static final class MergePlan {
        public MergeStep[] steps;
        public Integer playing;
    }

    /** Returns the episode-merge plan, or null so the caller can merge the lists itself. */
    public static MergePlan episodeMerge(String[] keptNames, String[] freshNames, String[] freshUrls, int playing, boolean rev) {
        if (!LOADED || keptNames == null || freshNames == null || freshUrls == null) return null;
        if (freshNames.length != freshUrls.length) return null;
        try {
            Gson gson = new Gson();
            String json = nativeEpisodeMerge(gson.toJson(keptNames), gson.toJson(freshNames), gson.toJson(freshUrls), playing, rev);
            return json == null ? null : gson.fromJson(json, MergePlan.class);
        } catch (Throwable error) {
            return null;
        }
    }

    public static final class Ranked {
        public int index;
        public int score;
    }

    /** Returns the ordered search cards, or null so the caller can order them itself. */
    public static Ranked[] searchOrder(String[] ids, String[] titles, String keyword, int[] penalties, int limit) {
        if (!LOADED || ids == null || titles == null || ids.length != titles.length) return null;
        try {
            Gson gson = new Gson();
            String json = nativeSearchOrder(gson.toJson(ids), gson.toJson(titles), keyword == null ? "" : keyword,
                    gson.toJson(penalties == null ? new int[0] : penalties), limit);
            return json == null ? null : gson.fromJson(json, Ranked[].class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns one title's relevance score (lower is better), or -1 so the caller can rank it itself. */
    public static int rankScore(String title, String keyword) {
        if (!LOADED) return -1;
        try {
            return nativeRankScore(title == null ? "" : title, keyword == null ? "" : keyword);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static final class Selection {
        public boolean ok;
        public String error;
        public Update data;
    }

    public static final class Update {
        public int schemaVersion;
        public String packageName, flavor, versionName, url, sha256, notes;
        public int versionCode, minSdk;
        public long size;
        public String[] abis;
    }

    public static final class NoteEntry {
        public String tag, text;
    }

    public static final class NoteInfo {
        public String minVersion, importantReason, plain;
        public NoteEntry[] items;
    }

    public static final class NoteSelection {
        public boolean ok;
        public String error;
        public NoteInfo data;
    }

    /** Returns the validated update selection, or null so the caller can validate itself. */
    public static Selection selectUpdate(String requestJson) {
        if (!LOADED) return null;
        try {
            String json = nativeSelectUpdate(requestJson == null ? "{}" : requestJson);
            return json == null ? null : new Gson().fromJson(json, Selection.class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the parsed release notes, or null so the caller can parse them itself. */
    public static NoteSelection releaseNotes(String text) {
        if (!LOADED) return null;
        try {
            String json = nativeReleaseNotes(text == null ? "" : text);
            return json == null ? null : new Gson().fromJson(json, NoteSelection.class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when candidate is newer, 0 when not, -1 so the caller can compare itself. */
    public static int versionNewer(String candidate, String current) {
        if (!LOADED) return -1;
        try {
            return nativeVersionNewer(candidate == null ? "" : candidate, current == null ? "" : current);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when this build is below the release minimum, 0 when not, -1 so the caller can decide. */
    public static int versionMandatory(String minimum, String release, String current) {
        if (!LOADED) return -1;
        try {
            return nativeVersionMandatory(minimum == null ? "" : minimum,
                    release == null ? "" : release, current == null ? "" : current);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The normalized mirror directory, "" when invalid, or null so the caller can parse it itself. */
    public static String mirrorBase(String value) {
        if (!LOADED) return null;
        try {
            return nativeMirrorBase(value == null ? "" : value);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The mirror copy URL, "" when the asset is not mirrored, or null so the caller can map it itself. */
    public static String mirrorAsset(String base, String githubUrl) {
        if (!LOADED || base == null || githubUrl == null) return null;
        try {
            return nativeMirrorAsset(base, githubUrl);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the URL belongs to the mirror, 0 when not, -1 so the caller can decide. */
    public static int mirrorOwns(String base, String url) {
        if (!LOADED || base == null || url == null) return -1;
        try {
            return nativeMirrorOwns(base, url);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Free bytes needed before downloading, or -1 so the caller can compute it itself. */
    public static long storageRequired(long packageBytes) {
        if (!LOADED) return -1;
        try {
            return nativeStorageRequired(packageBytes);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when there is enough space, 0 when not, -1 so the caller can decide. */
    public static int storageEnough(long available, long packageBytes) {
        if (!LOADED) return -1;
        try {
            return nativeStorageEnough(available, packageBytes);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** "" when the URL is acceptable, the message when not, or null so the caller can validate itself. */
    public static String updateHttpValidate(String url) {
        if (!LOADED) return null;
        try {
            return nativeUpdateHttpValidate(url == null ? "" : url);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 for a redirect status, 0 for any other status, -1 so the caller can decide. */
    public static int updateHttpIsRedirect(int code) {
        if (!LOADED) return -1;
        try {
            return nativeUpdateHttpIsRedirect(code);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The API failure message, "" when none, or null so the caller can decide. */
    public static String updateHttpApiError(String host, int code, String remaining, String retryAfter) {
        if (!LOADED) return null;
        try {
            return nativeUpdateHttpApiError(host == null ? "" : host, code, remaining, retryAfter);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 for a cached package name, 0 when not, -1 so the caller can filter itself. */
    public static int storageCacheFile(String name) {
        if (!LOADED) return -1;
        try {
            return nativeStorageCacheFile(name == null ? "" : name);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the cached package is expired, 0 when not, -1 so the caller can decide. */
    public static int storageCacheExpired(long now, long modified) {
        if (!LOADED) return -1;
        try {
            return nativeStorageCacheExpired(now, modified);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** "" when the maintenance endpoint is acceptable, the message when not, or null for a Java fallback. */
    public static String maintenanceValidate(String url, boolean debug) {
        if (!LOADED) return null;
        try {
            return nativeMaintenanceValidate(url == null ? "" : url, debug);
        } catch (Throwable error) {
            return null;
        }
    }

    /** "" when the response may be read as text, the message when not, or null for a Java fallback. */
    public static String maintenanceTextError(int status, boolean hasBody) {
        if (!LOADED) return null;
        try {
            return nativeMaintenanceTextError(status, hasBody);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when appending the chunk would pass the cap, 0 when it fits, -1 for a Java fallback. */
    public static int maintenanceReadOverBudget(int read, int chunk, int cap) {
        if (!LOADED) return -1;
        try {
            return nativeMaintenanceReadOverBudget(read, chunk, cap);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Sanitized crash-trail call name, or null for a Java fallback. */
    public static String crashTrailName(String value) {
        if (!LOADED) return null;
        try {
            return nativeCrashTrailName(value == null ? "" : value);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Sanitized plugin-package key, or null for a Java fallback. */
    public static String crashTrailPack(String value) {
        if (!LOADED) return null;
        try {
            return nativeCrashTrailPack(value == null ? "" : value);
        } catch (Throwable error) {
            return null;
        }
    }

    /** First call index to list (newest window), or -1 for a Java fallback. */
    public static int crashTrailNewestStart(int total) {
        if (!LOADED) return -1;
        try {
            return nativeCrashTrailNewestStart(total);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Non-negative age, or Long.MIN_VALUE for a Java fallback. */
    public static long crashTrailAge(long exitTime, long at) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeCrashTrailAge(exitTime, at);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** Remaining rest time (0 when over), or Long.MIN_VALUE for a Java fallback. */
    public static long sourceBenchRemaining(long until, long now) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeSourceBenchRemaining(until, now);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** Next failed-round count (capped), or -1 for a Java fallback. */
    public static int sourceBenchFailedRound(int rounds) {
        if (!LOADED) return -1;
        try {
            return nativeSourceBenchFailedRound(rounds);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** End of a new rest window, or Long.MIN_VALUE for a Java fallback. */
    public static long sourceBenchRestUntil(long now) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeSourceBenchRestUntil(now);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** 0 when none, 1 not home, 2 not ready, 3 already warmed, -1 for a Java fallback. */
    public static int sourceWarmupSkip(boolean onHome, boolean ready, boolean warmed) {
        if (!LOADED) return -1;
        try {
            return nativeSourceWarmupSkip(onHome, ready, warmed);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when search plugins may start, 0 when not, -1 for a Java fallback. */
    public static int sourceWarmupSearchAllowed(boolean lowRam, long totalMem) {
        if (!LOADED) return -1;
        try {
            return nativeSourceWarmupSearchAllowed(lowRam, totalMem);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Oldest "recent" timestamp, or Long.MIN_VALUE for a Java fallback. */
    public static long sourceWarmupRecentCutoff(long now) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeSourceWarmupRecentCutoff(now);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** 1 when the next aggregate-search page cannot start, 0 when it may, -1 for a Java fallback. */
    public static int searchPageBlocked(boolean keyEmpty, boolean loading, boolean exhausted,
                                        boolean failed, boolean retry) {
        if (!LOADED) return -1;
        try {
            return nativeSearchPageBlocked(keyEmpty, loading, exhausted, failed, retry);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the empty-scan cap stops this page, 0 when it may run, -1 for a Java fallback. */
    public static int searchScanBlocked(boolean scanning, int emptyScans) {
        if (!LOADED) return -1;
        try {
            return nativeSearchScanBlocked(scanning, emptyScans);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the list is not near its end and the call is not forced, -1 for a Java fallback. */
    public static int searchScrollBlocked(boolean force, boolean nearEnd) {
        if (!LOADED) return -1;
        try {
            return nativeSearchScrollBlocked(force, nearEnd);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when another automatic retry is allowed, 0 when not, -1 for a Java fallback. */
    public static int searchRetryAllowed(int attempt) {
        if (!LOADED) return -1;
        try {
            return nativeSearchRetryAllowed(attempt);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Retry delay in ms, or Long.MIN_VALUE for a Java fallback. */
    public static long searchRetryDelay(int attempt) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeSearchRetryDelay(attempt);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** The v2 source identity, or null for a Java fallback. */
    public static String sourceIdentity(String json) {
        if (!LOADED) return null;
        try {
            return nativeSourceIdentity(json == null ? "" : json);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the coordinates are finite and in range, 0 when not, -1 for a Java fallback. */
    public static int weatherValidCoordinates(double latitude, double longitude) {
        if (!LOADED) return -1;
        try {
            return nativeWeatherValidCoordinates(latitude, longitude);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for CN/HK/MO/TW, 0 otherwise, -1 for a Java fallback. */
    public static int weatherChinese(String country) {
        if (!LOADED) return -1;
        try {
            return nativeWeatherChinese(country == null ? "" : country);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** "zh-CN" or "en", or null for a Java fallback. */
    public static String weatherLanguage(String country) {
        if (!LOADED) return null;
        try {
            return nativeWeatherLanguage(country == null ? "" : country);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Administrative name without its suffix, or null for a Java fallback. */
    public static String weatherBare(String name) {
        if (!LOADED) return null;
        try {
            return nativeWeatherBare(name == null ? "" : name);
        } catch (Throwable error) {
            return null;
        }
    }

    /** City label for the current location, or null for a Java fallback. */
    public static String weatherDisplayCity(String city, String country, boolean hasHan) {
        if (!LOADED) return null;
        try {
            return nativeWeatherDisplayCity(city == null ? "" : city, country == null ? "" : country, hasHan);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the two points are under 10 km apart, 0 when not, -1 for a Java fallback. */
    public static int weatherSameArea(double latitude, double longitude, double lat, double lon) {
        if (!LOADED) return -1;
        try {
            return nativeWeatherSameArea(latitude, longitude, lat, lon);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** `["province","city"]` for a mainland ipip.net answer, "" for none, null for a fallback. */
    public static String weatherIpip(String json) {
        if (!LOADED) return null;
        try {
            return nativeWeatherIpip(json == null ? "" : json);
        } catch (Throwable error) {
            return null;
        }
    }

    /** `lat,lon` of the chosen geocoding row, "" for none, null for a Java fallback. */
    public static String weatherPick(String json, String province, String city) {
        if (!LOADED) return null;
        try {
            return nativeWeatherPick(json == null ? "" : json, province == null ? "" : province,
                    city == null ? "" : city);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 0 acceptable, 1 empty/too long, 2 malformed, -1 for a Java fallback. */
    public static int sourceUrlStatus(String input) {
        if (!LOADED) return -1;
        try {
            return nativeSourceUrlStatus(input == null ? "" : input);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the line name is over budget or carries control characters, 0 when fine, -1 fallback. */
    public static int sourceNameStatus(String name) {
        if (!LOADED) return -1;
        try {
            return nativeSourceNameStatus(name == null ? "" : name);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the aggregate metadata name is usable, 0 when not, -1 for a Java fallback. */
    public static int sourceMetadataName(String name) {
        if (!LOADED) return -1;
        try {
            return nativeSourceMetadataName(name == null ? "" : name);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The file stem naming the line, "" for the host fallback, null for a Java fallback. */
    public static String sourceFallback(String url) {
        if (!LOADED) return null;
        try {
            return nativeSourceFallback(url == null ? "" : url);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Cloud-drive family of a line name, or null for a Java fallback. */
    public static String driveFamily(String flag) {
        if (!LOADED) return null;
        try {
            return nativeDriveFamily(flag == null ? "" : flag);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the message is an explicit expired-login failure, 0 when not, -1 for a Java fallback. */
    public static int driveExpired(String message) {
        if (!LOADED) return -1;
        try {
            return nativeDriveExpired(message == null ? "" : message);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the message says the drive was never logged in, 0 when not, -1 for a Java fallback. */
    public static int driveMissing(String message) {
        if (!LOADED) return -1;
        try {
            return nativeDriveMissing(message == null ? "" : message);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** `[family, missing, text]` for a refused line, or null for a Java fallback. */
    public static String driveLoginNeeded(String flag, String said, boolean missing) {
        if (!LOADED) return null;
        try {
            return nativeDriveLoginNeeded(flag == null ? "" : flag, said == null ? "" : said, missing);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The login-needed text, or null for a Java fallback. */
    public static String driveLoginText(String json) {
        if (!LOADED) return null;
        try {
            return nativeDriveLoginText(json == null ? "" : json);
        } catch (Throwable error) {
            return null;
        }
    }

    /** One status row, or null for a Java fallback. */
    public static String driveStatusText(String name, boolean scanned, boolean failing, boolean known) {
        if (!LOADED) return null;
        try {
            return nativeDriveStatusText(name == null ? "" : name, scanned, failing, known);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Next failing-play count, or -1 for a Java fallback (the fallback yields the same). */
    public static int driveFailedCount(int current, boolean ok) {
        if (!LOADED) return -1;
        try {
            return nativeDriveFailedCount(current, ok);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the saved line gives way to the first, 0 when it stays, -1 for a Java fallback. */
    public static int driveEntryFirst(boolean savedNull, boolean needsScan, boolean savedScanned, boolean firstScanned) {
        if (!LOADED) return -1;
        try {
            return nativeDriveEntryFirst(savedNull, needsScan, savedScanned, firstScanned);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Weather family 0..8, or -1 for a Java fallback. */
    public static int weatherKind(int code) {
        if (!LOADED) return -1;
        try {
            return nativeWeatherKind(code);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Chinese weather description, or null for a Java fallback. */
    public static String weatherDescribe(int code) {
        if (!LOADED) return null;
        try {
            return nativeWeatherDescribe(code);
        } catch (Throwable error) {
            return null;
        }
    }

    /** WMO code for a WWO code (-1 when unknown), or -2 for a Java fallback. */
    public static int weatherFromWwo(int code) {
        if (!LOADED) return -2;
        try {
            return nativeWeatherFromWwo(code);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** 1 when the sun is up at the place, 0 when not, -1 for a Java fallback. */
    public static int weatherDaylight(double latitude, double longitude, long utcMillis) {
        if (!LOADED) return -1;
        try {
            return nativeWeatherDaylight(latitude, longitude, utcMillis);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** `temp,code` from a wttr.in answer, "" when unusable, null for a Java fallback. */
    public static String weatherWttr(String json) {
        if (!LOADED) return null;
        try {
            return nativeWeatherWttr(json == null ? "" : json);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the search gate waits for the config, 0 when not, -1 for a Java fallback. */
    public static int sourceGateWait(boolean configuredEmpty) {
        if (!LOADED) return -1;
        try {
            return nativeSourceGateWait(configuredEmpty);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the site's searchable flag is 1, 0 when not, -1 for a Java fallback. */
    public static int sourceSearchable(int flag) {
        if (!LOADED) return -1;
        try {
            return nativeSourceSearchable(flag);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the name is blank, 0 when it says something, -1 for a Java fallback. */
    public static int sourceAutomaticName(String name) {
        if (!LOADED) return -1;
        try {
            return nativeSourceAutomaticName(name == null ? "" : name);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when an existing name may be reused, 0 when blank, -1 for a Java fallback. */
    public static int sourceUsableName(String name) {
        if (!LOADED) return -1;
        try {
            return nativeSourceUsableName(name == null ? "" : name);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the metadata download passed 2 MiB, 0 when not, -1 for a Java fallback. */
    public static int sourceMetadataTooLarge(int bytes) {
        if (!LOADED) return -1;
        try {
            return nativeSourceMetadataTooLarge(bytes);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Index of the drive option to pick, or -1 for a Java fallback. */
    public static int cloudChooseIndex(String labelsJson, boolean quark, boolean baidu) {
        if (!LOADED) return -1;
        try {
            return nativeCloudChooseIndex(labelsJson == null ? "" : labelsJson, quark, baidu);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 while a repeat pick is inside its window, 0 when free, -1 for a Java fallback. */
    public static int cloudRepeatBlocked(long lastPick, long now, long window) {
        if (!LOADED) return -1;
        try {
            return nativeCloudRepeatBlocked(lastPick, now, window);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** `total,since` after one frame, or null for a Java fallback. */
    public static String cloudWaitUpdate(boolean showing, long total, long since, long now) {
        if (!LOADED) return null;
        try {
            return nativeCloudWaitUpdate(showing, total, since, now);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Monotonic paused milliseconds, or Long.MIN_VALUE for a Java fallback. */
    public static long cloudPaused(long total, long since, long now) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeCloudPaused(total, since, now);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** version >= 0, -1 when the name is not an update package, -2 for a Java fallback. */
    public static int cacheUpdateVersion(String name) {
        if (!LOADED) return -2;
        try {
            return nativeCacheUpdateVersion(name == null ? "" : name);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** 1 when the package may be deleted, 0 when it must stay, -1 for a Java fallback. */
    public static int cacheInstalledUpdate(int version, int running) {
        if (!LOADED) return -1;
        try {
            return nativeCacheInstalledUpdate(version, running);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The file-name stem, or null for a Java fallback. */
    public static String cachePluginStem(String name) {
        if (!LOADED) return null;
        try {
            return nativeCachePluginStem(name == null ? "" : name);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the plugin group is expired, 0 when not, -1 for a Java fallback. */
    public static int cachePluginExpired(long newest, long now, boolean staging) {
        if (!LOADED) return -1;
        try {
            return nativeCachePluginExpired(newest, now, staging);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the file is older than the cutoff, 0 when not, -1 for a Java fallback. */
    public static int cacheOlderThan(long modified, long cutoff) {
        if (!LOADED) return -1;
        try {
            return nativeCacheOlderThan(modified, cutoff);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the device-info header is safe, 0 when not, -1 for a Java fallback. */
    public static int logDeviceInfoValid(String value) {
        if (!LOADED) return -1;
        try {
            return nativeLogDeviceInfoValid(value == null ? "" : value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the device-id header is well formed, 0 when not, -1 for a Java fallback. */
    public static int logDeviceIdValid(String value) {
        if (!LOADED) return -1;
        try {
            return nativeLogDeviceIdValid(value == null ? "" : value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The refusal message, or null for a Java fallback. */
    public static String logRejectedMessage(int status, String reason) {
        if (!LOADED) return null;
        try {
            return nativeLogRejectedMessage(status, reason == null ? "" : reason);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The receiver's sanitized error word, or null for a Java fallback. */
    public static String logReason(String text) {
        if (!LOADED) return null;
        try {
            return nativeLogReason(text == null ? "" : text);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the receipt confirms the batch, 0 when not, -1 for a Java fallback. */
    public static int logReceiptValid(boolean persisted, String batchId, String receiptBatch,
                                      long sent, long receiptBytes, String digest,
                                      String receiptSha, String reportId) {
        if (!LOADED) return -1;
        try {
            return nativeLogReceiptValid(persisted, batchId == null ? "" : batchId,
                    receiptBatch == null ? "" : receiptBatch, sent, receiptBytes,
                    digest == null ? "" : digest, receiptSha == null ? "" : receiptSha,
                    reportId == null ? "" : reportId);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the mirror is too slow, 0 when not, -1 for a Java fallback. */
    public static int updateMirrorTooSlow(long elapsedMs, long bytes) {
        if (!LOADED) return -1;
        try {
            return nativeUpdateMirrorTooSlow(elapsedMs, bytes);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** KB/s, or -1 for a Java fallback. Zero milliseconds means zero. */
    public static long updateKbps(long bytes, long ms) {
        if (!LOADED) return -1;
        try {
            return nativeUpdateKbps(bytes, ms);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The sanitized diagnostic line, or null for a Java fallback. */
    public static String logSanitize(String value) {
        if (!LOADED) return null;
        try {
            return nativeLogSanitize(value == null ? "" : value);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The bounded exception summary, or null for a Java fallback. */
    public static String crashSummary(String payload) {
        if (!LOADED) return null;
        try {
            return nativeCrashSummary(payload == null ? "" : payload);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The native tombstone summary, or null for a Java fallback. */
    public static String crashTombstone(byte[] data) {
        if (!LOADED || data == null) return null;
        try {
            return nativeCrashTombstone(data);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The bounded package name, or null for a Java fallback. */
    public static String externalPkg(String name) {
        if (!LOADED) return null;
        try {
            return nativeExternalPkg(name);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The key name without its KEYCODE_ prefix, or null for a Java fallback. */
    public static String externalKeyName(String code) {
        if (!LOADED) return null;
        try {
            return nativeExternalKeyName(code);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The key line, an empty string when it must not be logged, or null for a Java fallback. */
    public static String externalKeyDetail(String code, boolean media, boolean virtualDevice, String screen) {
        if (!LOADED) return null;
        try {
            return nativeExternalKeyDetail(code, media, virtualDevice, screen);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The HTTP-control line, an empty string when it must not be logged, or null for a Java fallback. */
    public static String externalHttpDetail(String job, String type, String remote) {
        if (!LOADED) return null;
        try {
            return nativeExternalHttpDetail(job, type, remote);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 for a media/assist key, 0 for another key, -1 for a Java fallback. */
    public static int externalMediaKey(int code) {
        if (!LOADED) return -1;
        try {
            return nativeExternalMediaKey(code);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The canonical guard state, or null for a Java fallback. */
    public static String startupParse(String text) {
        if (!LOADED) return null;
        try {
            return nativeStartupParse(text);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The state after one process start, or null for a Java fallback. */
    public static String startupStarted(String state, boolean onPurpose) {
        if (!LOADED) return null;
        try {
            return nativeStartupStarted(state, onPurpose);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The state after a load begins, or null for a Java fallback. */
    public static String startupLoading(String state, boolean automatic) {
        if (!LOADED) return null;
        try {
            return nativeStartupLoading(state, automatic);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The state after a deliberate disarm, or null for a Java fallback. */
    public static String startupDisarm(String state) {
        if (!LOADED) return null;
        try {
            return nativeStartupDisarm(state);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The clean state after 15 stable seconds, or null for a Java fallback. */
    public static String startupStable() {
        if (!LOADED) return null;
        try {
            return nativeStartupStable();
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when automatic loads are paused, 0 when not, -1 for a Java fallback. */
    public static int startupPaused(String state) {
        if (!LOADED) return -1;
        try {
            return nativeStartupPaused(state);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the last user-requested retry failed, 0 when not, -1 for a Java fallback. */
    public static int startupRetryFailed(String state) {
        if (!LOADED) return -1;
        try {
            return nativeStartupRetryFailed(state);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when that exit record is a decision made after arming, 0 when not, -1 for a Java fallback. */
    public static int startupOnPurpose(int reason, long exitAt, long armedAt) {
        if (!LOADED) return -1;
        try {
            return nativeStartupOnPurpose(reason, exitAt, armedAt);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** "allowed windowStart used" after one take, or null for a Java fallback. */
    public static String lineBudgetTake(int lines, long windowMs, long windowStart, int used, long now) {
        if (!LOADED) return null;
        try {
            return nativeLineBudgetTake(lines, windowMs, windowStart, used, now);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the trim level means memory pressure, 0 when not, -1 for a Java fallback. */
    public static int memoryTrimRelevant(int level) {
        if (!LOADED) return -1;
        try {
            return nativeMemoryTrimRelevant(level);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** "allowed lastLogged level" after one repeat check, or null for a Java fallback. */
    public static String memoryShouldLog(String lastLevel, long lastLogged, String level, long now) {
        if (!LOADED) return null;
        try {
            return nativeMemoryShouldLog(lastLevel, lastLogged, level, now);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The memory_trim detail line, or null for a Java fallback. */
    public static String memoryDetail(String level, long availMb, long thresholdMb, boolean low,
                                      long javaMb, long nativeMb) {
        if (!LOADED) return null;
        try {
            return nativeMemoryDetail(level, availMb, thresholdMb, low, javaMb, nativeMb);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The media-source label, or null for a Java fallback. */
    public static String playbackVia(String url) {
        if (!LOADED) return null;
        try {
            return nativePlaybackVia(url);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Milliseconds since the mark, or -1 for a Java fallback. */
    public static long playbackAccountDelta(long now, long mark) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackAccountDelta(now, mark);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 played, 2 buffered, 0 neither, -1 for a Java fallback. */
    public static int playbackCountKind(int state, boolean playRequested, long ready, boolean seeking) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackCountKind(state, playRequested, ready, seeking);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Readiness after a transition, or Long.MIN_VALUE for a Java fallback. */
    public static long playbackReadyAt(int next, long ready, long started, long mark) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativePlaybackReadyAt(next, ready, started, mark);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** 1 when this transition starts a buffer, 0 when not, -1 for a Java fallback. */
    public static int playbackStartsBuffer(int next, int state, long ready, boolean playRequested, boolean seeking) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackStartsBuffer(next, state, ready, playRequested, seeking);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when a seek waits for the next READY, 0 when not, -1 for a Java fallback. */
    public static int playbackSeekingAfterSeek(int state) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackSeekingAfterSeek(state);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** AVAILABLE=0, INVALID=1, TRANSIENT=2, or -1 for a Java fallback. */
    public static int resourceFailureStatus(boolean transientType, String messages) {
        if (!LOADED) return -1;
        try {
            return nativeResourceFailureStatus(transientType, messages == null ? "" : messages);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the failure is a cancellation, 0 when not, -1 for a Java fallback. */
    public static int resourceIsCancellation(boolean cancelType, String messages) {
        if (!LOADED) return -1;
        try {
            return nativeResourceIsCancellation(cancelType, messages == null ? "" : messages);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** AVAILABLE=0, INVALID=1, TRANSIENT=2, or -1 for a Java fallback. */
    public static int resourceDetailStatus(boolean resultNull, boolean hasMsg, String message,
                                           boolean listEmpty, boolean hasPlayable) {
        if (!LOADED) return -1;
        try {
            return nativeResourceDetailStatus(resultNull, hasMsg, message == null ? "" : message,
                    listEmpty, hasPlayable);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** AVAILABLE=0, INVALID=1, TRANSIENT=2, or -1 for a Java fallback. */
    public static int resourcePlaybackStatus(int errorStatus, boolean resultNull, boolean hasMsg,
                                             String message, boolean urlEmpty) {
        if (!LOADED) return -1;
        try {
            return nativeResourcePlaybackStatus(errorStatus, resultNull, hasMsg,
                    message == null ? "" : message, urlEmpty);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the card is a real search result, 0 when not, -1 for a Java fallback. */
    public static int resourceIsSearchCard(boolean hasId, boolean hasName, boolean folder, boolean action) {
        if (!LOADED) return -1;
        try {
            return nativeResourceIsSearchCard(hasId, hasName, folder, action);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** KEEP=0, DROP_DECODERS=1, GIVE_UP=2, or -1 for a Java fallback. */
    public static int devicePayloadFit(int stage, int encodedLength) {
        if (!LOADED) return -1;
        try {
            return nativeDevicePayloadFit(stage, encodedLength);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** One-decimal megabyte text, or null so the caller can format it in Java. */
    public static String deviceFormatMb(long bytes) {
        if (!LOADED) return null;
        try {
            return nativeDeviceFormatMb(bytes);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when one more decoder name fits, 0 when the cap is reached, -1 for a Java fallback. */
    public static int deviceDecoderRoom(int count) {
        if (!LOADED) return -1;
        try {
            return nativeDeviceDecoderRoom(count);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** `emptyRounds,paused` after one category page, or null for a Java fallback. */
    public static String discoveryScanStep(int emptyRounds, int before, int after, boolean more) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryScanStep(emptyRounds, before, after, more);
        } catch (Throwable error) {
            return null;
        }
    }

    /** `next,exhausted` after one raw page, or null for a Java fallback. */
    public static String sourcePageStep(int next, boolean exhausted, boolean empty, boolean added, int pageCount) {
        if (!LOADED) return null;
        try {
            return nativeSourcePageStep(next, exhausted, empty, added, pageCount);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The follow-up episode identity, or null for a Java fallback. */
    public static String followEpisodeKey(String name, String url, int unknown) {
        if (!LOADED) return null;
        try {
            return nativeFollowEpisodeKey(name == null ? "" : name, url == null ? "" : url, unknown);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Slot JSON array for a title, or null for a Java fallback. */
    public static String titleSlots(String title, String readingsJson) {
        if (!LOADED) return null;
        try {
            return nativeTitleSlots(title == null ? "" : title, readingsJson == null ? "{}" : readingsJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Title prefix through the count-th slot, or null for a Java fallback. */
    public static String titlePrefix(String title, int count) {
        if (!LOADED) return null;
        try {
            return nativeTitlePrefix(title == null ? "" : title, count);
        } catch (Throwable error) {
            return null;
        }
    }

    /** First matching slot, -1 for no match, -2 for a Java fallback. */
    public static int titleIndex(String slotsJson, String query) {
        if (!LOADED) return -2;
        try {
            return nativeTitleIndex(slotsJson == null ? "[]" : slotsJson, query == null ? "" : query);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** Douban hot-word JSON, "" when empty, or null for a Java fallback. */
    public static String hotDouban(String body) {
        if (!LOADED) return null;
        try {
            return nativeHotDouban(body == null ? "" : body);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 360kan hot-word JSON for one category, "" when empty, or null for a Java fallback. */
    public static String hot360(String body, int category) {
        if (!LOADED) return null;
        try {
            return nativeHot360(body == null ? "" : body, category);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the title is due, 0 when not, -1 for a Java fallback. */
    public static int followDue(boolean hasEntry, int count, long checked, long now) {
        if (!LOADED) return -1;
        try {
            return nativeFollowDue(hasEntry, count, checked, now);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** `updated,count` after one check, or null for a Java fallback. */
    public static String followChecked(int previous, int count) {
        if (!LOADED) return null;
        try {
            return nativeFollowChecked(previous, count);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Stored count after opening the title, or -1 for a Java fallback. */
    public static int followSeen(int previous, int count) {
        if (!LOADED) return -1;
        try {
            return nativeFollowSeen(previous, count);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when a delivery still matches the stored count, 0 when not, -1 for a Java fallback. */
    public static int followAnnounced(int entryCount, int deliveredCount) {
        if (!LOADED) return -1;
        try {
            return nativeFollowAnnounced(entryCount, deliveredCount);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The update notice sentence, or null for a Java fallback. */
    public static String followNotice(int updates, String firstName) {
        if (!LOADED) return null;
        try {
            return nativeFollowNotice(updates, firstName == null ? "" : firstName);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the title may be checked, 0 when skipped, -1 for a Java fallback. */
    public static int followTitleAllowed(boolean sitePresent, String vodId) {
        if (!LOADED) return -1;
        try {
            return nativeFollowTitleAllowed(sitePresent, vodId == null ? "" : vodId);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when a recent series history may be followed, 0 when not, -1 for a Java fallback. */
    public static int followRecent(long createTime, long oldest, String name, String remarks) {
        if (!LOADED) return -1;
        try {
            return nativeFollowRecent(createTime, oldest, name == null ? "" : name, remarks == null ? "" : remarks);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** `(slot,item)` order plan JSON, or null for a Java fallback. */
    public static String sourceOrder(String inputJson) {
        if (!LOADED) return null;
        try {
            return nativeSourceOrder(inputJson == null ? "" : inputJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Round-summary JSON, or null for a Java fallback. */
    public static String roundSummary(String inputJson) {
        if (!LOADED) return null;
        try {
            return nativeRoundSummary(inputJson == null ? "" : inputJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Fixed error family for a Throwable family chain, or null for a Java fallback. */
    public static String roundError(String namesJson) {
        if (!LOADED) return null;
        try {
            return nativeRoundError(namesJson == null ? "[]" : namesJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Matched titles as a JSON array, or null for a Java fallback. */
    public static String shortDramaMatch(String entriesJson, String query, int limit) {
        if (!LOADED) return null;
        try {
            return nativeShortDramaMatch(entriesJson == null ? "[]" : entriesJson, query == null ? "" : query, limit);
        } catch (Throwable error) {
            return null;
        }
    }

    /** `{"term":...}` with a string or null, or null for a Java fallback. */
    public static String shortDramaSearchTerm(String title, String query, String initialsJson, String pinyin) {
        if (!LOADED) return null;
        try {
            return nativeShortDramaSearchTerm(title == null ? "" : title, query == null ? "" : query,
                    initialsJson == null ? "[]" : initialsJson, pinyin == null ? "" : pinyin);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the title contains the query, 0 when not, -1 for a Java fallback. */
    public static int shortDramaContains(String title, String query, String initialsJson, String pinyin) {
        if (!LOADED) return -1;
        try {
            return nativeShortDramaContains(title == null ? "" : title, query == null ? "" : query,
                    initialsJson == null ? "[]" : initialsJson, pinyin == null ? "" : pinyin);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when any explicit restricted label is present, 0 when not, -1 for a Java fallback. */
    public static int contentAdult(String valuesJson) {
        if (!LOADED) return -1;
        try {
            return nativeContentAdult(valuesJson == null ? "[]" : valuesJson);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for an adult numeric age in a declared age facet, 0 when not, -1 for a Java fallback. */
    public static int contentAdultAge(String key, String label, String valuesJson) {
        if (!LOADED) return -1;
        try {
            return nativeContentAdultAge(key == null ? "" : key, label == null ? "" : label,
                    valuesJson == null ? "[]" : valuesJson);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a movie label, 0 when not, -1 for a Java fallback. */
    public static int contentMovie(String label) {
        if (!LOADED) return -1;
        try {
            return nativeContentMovie(label == null ? "" : label);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a television label, 0 when not, -1 for a Java fallback. */
    public static int contentTelevision(String label) {
        if (!LOADED) return -1;
        try {
            return nativeContentTelevision(label == null ? "" : label);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a variety label, 0 when not, -1 for a Java fallback. */
    public static int contentVariety(String label) {
        if (!LOADED) return -1;
        try {
            return nativeContentVariety(label == null ? "" : label);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when explicit metadata marks adult content, 0 when not, -1 for a Java fallback. */
    public static int contentMetadata(String metadataJson) {
        if (!LOADED) return -1;
        try {
            return nativeContentMetadata(metadataJson == null ? "{}" : metadataJson);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoveryMatchesText(String selected, String labelsJson) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryMatchesText(selected == null ? "" : selected,
                    labelsJson == null ? "[]" : labelsJson);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoveryHasGenre(String labelsJson) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryHasGenre(labelsJson == null ? "[]" : labelsJson);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoveryRegionMatches(String selected, String metadata) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryRegionMatches(selected == null ? "" : selected, metadata == null ? "" : metadata);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoveryYearMatches(String selected, String metadata) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryYearMatches(selected == null ? "" : selected, metadata == null ? "" : metadata);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoverySortEquivalent(String selected, String label, String value) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoverySortEquivalent(selected == null ? "" : selected,
                    label == null ? "" : label, value == null ? "" : value);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoveryTextEquivalent(String left, String right) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryTextEquivalent(left == null ? "" : left, right == null ? "" : right);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoveryRegionEquivalent(String left, String right) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryRegionEquivalent(left == null ? "" : left, right == null ? "" : right);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoveryYearEquivalent(String left, String right) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryYearEquivalent(left == null ? "" : left, right == null ? "" : right);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static String discoveryCategoryRegion(String name) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryCategoryRegion(name == null ? "" : name);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns the planned query JSON, or null so the caller can run its Java planner. */
    public static String discoveryPlan(String stateJson, String categoriesJson, boolean adultSite) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryPlan(stateJson == null ? "{}" : stateJson,
                    categoriesJson == null ? "[]" : categoriesJson, adultSite);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Returns 1 for an accepted item, 0 for a rejected one, or -1 for a Java fallback. */
    public static int discoveryAccept(String inputJson) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryAccept(inputJson == null ? "{}" : inputJson);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Returns the planned Douban request JSON, or null so the caller can build it in Java. */
    public static String discoveryCatalogRequests(String stateJson, int page) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryCatalogRequests(stateJson == null ? "{}" : stateJson, page);
        } catch (Throwable error) {
            return null;
        }
    }

    public static int discoveryCatalogRefused(int code) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryCatalogRefused(code);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static long discoveryCatalogBlockedUntil(long now) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryCatalogBlockedUntil(now);
        } catch (Throwable error) {
            return -1;
        }
    }

    public static int discoveryCatalogFallback(boolean hasFallback, long now, long blockedUntil) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryCatalogFallback(hasFallback, now, blockedUntil);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the partial AiDj catalog still declares the saved selection, -1 for a Java fallback. */
    public static int aiDramaSelectionRestorable(String catalogJson, String scope, String saved) {
        if (!LOADED) return -1;
        try {
            return nativeAiDramaSelectionRestorable(catalogJson == null ? "{}" : catalogJson,
                    scope == null ? "" : scope, saved == null ? "" : saved);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when both AiDj queries are identical, 0 when not, -1 for a Java fallback. */
    public static int aiDramaSameQuery(String firstJson, String secondJson) {
        if (!LOADED) return -1;
        try {
            return nativeAiDramaSameQuery(firstJson == null ? "{}" : firstJson,
                    secondJson == null ? "{}" : secondJson);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the saved AiDj choices are declared by this native catalog, -1 for a Java fallback. */
    public static int aiDramaNativeEligible(String catalogJson, String scope, String saved) {
        if (!LOADED) return -1;
        try {
            return nativeAiDramaNativeEligible(catalogJson == null ? "{}" : catalogJson,
                    scope == null ? "" : scope, saved == null ? "" : saved);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the saved AiDj state is safe for the cold default page, -1 for a Java fallback. */
    public static int aiDramaDefaultEligible(String saved) {
        if (!LOADED) return -1;
        try {
            return nativeAiDramaDefaultEligible(saved == null ? "" : saved);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The next AiDj page cursor JSON, or null for a Java fallback. */
    public static String aiDramaPageStep(int next, int unproductive, int pageCount, boolean added) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaPageStep(next, unproductive, pageCount, added);
        } catch (Throwable error) {
            return null;
        }
    }

    /** A fresh AiDj state JSON for the catalog's first type, or null for a Java fallback. */
    public static String aiDramaStateNew(String catalogJson, String scope) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaStateNew(catalogJson == null ? "{}" : catalogJson,
                    scope == null ? "" : scope);
        } catch (Throwable error) {
            return null;
        }
    }

    /** `{"changed":bool,"state":{...}}` after one AiDj selection, or null for a Java fallback. */
    public static String aiDramaStateSelect(String catalogJson, String stateJson, String key, String value) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaStateSelect(catalogJson == null ? "{}" : catalogJson,
                    stateJson == null ? "{}" : stateJson, key == null ? "" : key, value == null ? "" : value);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The AiDj state JSON after applying saved choices, or null for a Java fallback. */
    public static String aiDramaStateRestore(String catalogJson, String stateJson, String saved) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaStateRestore(catalogJson == null ? "{}" : catalogJson,
                    stateJson == null ? "{}" : stateJson, saved == null ? "" : saved);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The canonical saved AiDj state JSON, or null for a Java fallback. */
    public static String aiDramaStateSerialize(String stateJson) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaStateSerialize(stateJson == null ? "{}" : stateJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The saved AiDj state reduced to its type, or null for a Java fallback. */
    public static String aiDramaStateTypeOnly(String saved) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaStateTypeOnly(saved == null ? "" : saved);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The normalized AiDj catalog JSON, or null for a Java fallback. */
    public static String aiDramaCatalogNormalize(String rawJson) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaCatalogNormalize(rawJson == null ? "{}" : rawJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** One AiDj metadata cache lookup, or null for a Java fallback. */
    public static String aiDramaCacheGet(String policyJson, long scope, String signature, long now) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaCacheGet(policyJson == null ? "" : policyJson, scope,
                    signature == null ? "" : signature, now);
        } catch (Throwable error) {
            return null;
        }
    }

    /** One AiDj metadata cache insert, or null for a Java fallback. */
    public static String aiDramaCachePut(String policyJson, long scope, String signature, boolean retained, long now) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaCachePut(policyJson == null ? "" : policyJson, scope,
                    signature == null ? "" : signature, retained, now);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The empty AiDj metadata cache policy, or null for a Java fallback. */
    public static String aiDramaCacheReset() {
        if (!LOADED) return null;
        try {
            return nativeAiDramaCacheReset();
        } catch (Throwable error) {
            return null;
        }
    }

    /** The clamped source-discovery budget in ms, or -1 for a Java fallback. */
    public static long sourceDiscoveryBudgetMillis(long timeout) {
        if (!LOADED) return -1;
        try {
            return nativeSourceDiscoveryBudgetMillis(timeout);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when another source retry is allowed, 0 when not, -1 for a Java fallback. */
    public static int sourceDiscoveryRetryAvailable(int attempts) {
        if (!LOADED) return -1;
        try {
            return nativeSourceDiscoveryRetryAvailable(attempts);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The next retry count, or -1 for a Java fallback. */
    public static int sourceDiscoveryRetryStart(boolean manual, int attempts) {
        if (!LOADED) return -1;
        try {
            return nativeSourceDiscoveryRetryStart(manual, attempts);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** One revision-scoped cache lookup, or null for a Java fallback. */
    public static String sourceDiscoveryCacheGet(long revision, long scope, boolean present) {
        if (!LOADED) return null;
        try {
            return nativeSourceDiscoveryCacheGet(revision, scope, present);
        } catch (Throwable error) {
            return null;
        }
    }

    /** One revision-scoped cache insert, or null for a Java fallback. */
    public static String sourceDiscoveryCachePut(long revision, long scope) {
        if (!LOADED) return null;
        try {
            return nativeSourceDiscoveryCachePut(revision, scope);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The normalized source-discovery categories JSON, or null for a Java fallback. */
    public static String sourceDiscoveryCategories(String rawJson) {
        if (!LOADED) return null;
        try {
            return nativeSourceDiscoveryCategories(rawJson == null ? "{}" : rawJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The AiDj source signature, or null for a Java fallback. */
    public static String aiDramaSignature(String key, int type, String api, String ext, String jar,
                                          String categories, String header) {
        if (!LOADED) return null;
        try {
            return nativeAiDramaSignature(key == null ? "" : key, type, api == null ? "" : api,
                    ext == null ? "" : ext, jar == null ? "" : jar,
                    categories == null ? "" : categories, header == null ? "" : header);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the AiDj messages contain the no-results phrase, 0 when not, -1 for a fallback. */
    public static int aiDramaNoResults(String messagesJson) {
        if (!LOADED) return -1;
        try {
            return nativeAiDramaNoResults(messagesJson == null ? "[]" : messagesJson);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The discovery filter defaults JSON, or null for a Java fallback. */
    public static String discoveryStateNew(String groupsJson) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryStateNew(groupsJson == null ? "{}" : groupsJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** `{"changed":bool,"values":{...}}` after one choice, or null for a Java fallback. */
    public static String discoveryStateSelect(String groupsJson, String valuesJson, String key, String value) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryStateSelect(groupsJson == null ? "{}" : groupsJson,
                    valuesJson == null ? "{}" : valuesJson, key == null ? "" : key, value == null ? "" : value);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The filter values JSON after restore, or null for a Java fallback. */
    public static String discoveryStateRestore(String groupsJson, String valuesJson, String saved) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryStateRestore(groupsJson == null ? "{}" : groupsJson,
                    valuesJson == null ? "{}" : valuesJson, saved == null ? "" : saved);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The content-free saved filter JSON, or null for a Java fallback. */
    public static String discoveryStateSerialize(String valuesJson) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryStateSerialize(valuesJson == null ? "{}" : valuesJson);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The normalized discovery page JSON, or null for a Java fallback. */
    public static String discoveryParse(String body) {
        if (!LOADED) return null;
        try {
            return nativeDiscoveryParse(body == null ? "" : body);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when another discovery page follows, 0 when not, -1 for a Java fallback. */
    public static int discoveryHasMore(int total, int rawCount, int start, int pageSize) {
        if (!LOADED) return -1;
        try {
            return nativeDiscoveryHasMore(total, rawCount, start, pageSize);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The search containment rank, or -1 for a Java fallback. */
    public static int searchRank(String candidate, String target) {
        if (!LOADED) return -1;
        try {
            return nativeSearchRank(candidate == null ? "" : candidate, target == null ? "" : target);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The bounded longest common substring length, or -1 for a Java fallback. */
    public static int searchLongestOverlap(String candidate, String query) {
        if (!LOADED) return -1;
        try {
            return nativeSearchLongestOverlap(candidate == null ? "" : candidate,
                    query == null ? "" : query);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The parsed season number, -1 when invalid, -2 for a Java fallback. */
    public static int searchSeasonNumber(String value) {
        if (!LOADED) return -2;
        try {
            return nativeSearchSeasonNumber(value == null ? "" : value);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** 1 when the score identifies the clicked work, 0 when not, -1 for a Java fallback. */
    public static int searchAccepts(int score) {
        if (!LOADED) return -1;
        try {
            return nativeSearchAccepts(score);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** NFKC plus quality-token removal, or null for a Java fallback. */
    public static String searchWithoutQuality(String value) {
        if (!LOADED) return null;
        try {
            return nativeSearchWithoutQuality(value == null ? "" : value);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The source with isolated year decorations removed, or null for a Java fallback. */
    public static String searchStripDecorations(String source, String target, String normalizedSource) {
        if (!LOADED) return null;
        try {
            return nativeSearchStripDecorations(source == null ? "" : source,
                    target == null ? "" : target, normalizedSource == null ? "" : normalizedSource);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The first isolated year decoration, empty when none, or null for a Java fallback. */
    public static String searchDecoratedYear(String source, String target, String normalizedSource) {
        if (!LOADED) return null;
        try {
            return nativeSearchDecoratedYear(source == null ? "" : source,
                    target == null ? "" : target, normalizedSource == null ? "" : normalizedSource);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The aggregate-search progress line, or null for a Java fallback. */
    public static String searchStatus(int completed, int total, int hits, int failed, String lastError) {
        if (!LOADED) return null;
        try {
            return nativeSearchStatus(completed, total, hits, failed, lastError == null ? "" : lastError);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The closed-round diagnostic line, or null for a Java fallback. */
    public static String searchRound(String input) {
        if (!LOADED) return null;
        try {
            return nativeSearchRound(input == null ? "{}" : input);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Declared totals only (`共24集`), or null for a Java fallback. */
    public static String posterTotalEpisodes(String remarks) {
        if (!LOADED) return null;
        try {
            return nativePosterTotalEpisodes(remarks == null ? "" : remarks);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Totals, then update progress, then an episode name, or null for a Java fallback. */
    public static String posterEpisodes(String remarks) {
        if (!LOADED) return null;
        try {
            return nativePosterEpisodes(remarks == null ? "" : remarks);
        } catch (Throwable error) {
            return null;
        }
    }

    /** History remarks as an episode label, or null for a Java fallback. */
    public static String posterHistory(String remarks) {
        if (!LOADED) return null;
        try {
            return nativePosterHistory(remarks == null ? "" : remarks);
        } catch (Throwable error) {
            return null;
        }
    }

    /** `20:19` / `1:02:03`, empty when not meaningful, or null for a Java fallback. */
    public static String posterWatched(long position, long duration) {
        if (!LOADED) return null;
        try {
            return nativePosterWatched(position, duration);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The card rating, or null for a Java fallback. */
    public static String posterRating(String remarks, String score) {
        if (!LOADED) return null;
        try {
            return nativePosterRating(remarks == null ? "" : remarks, score == null ? "" : score);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The source label, or null for a Java fallback. */
    public static String posterSource(String name, String key) {
        if (!LOADED) return null;
        try {
            return nativePosterSource(name == null ? "" : name, key == null ? "" : key);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The combined card label, or null for a Java fallback. */
    public static String posterText(String remarks, String score) {
        if (!LOADED) return null;
        try {
            return nativePosterText(remarks == null ? "" : remarks, score == null ? "" : score);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The season an episode name states, -1 when none, -2 for a Java fallback. */
    public static int episodeSeason(String name) {
        if (!LOADED) return -2;
        try {
            return nativeEpisodeSeason(name == null ? "" : name);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** The episode match score (0-100), or -1 for a Java fallback. */
    public static int episodeScore(String candidate, int candidateNumber, String wanted, int wantedNumber) {
        if (!LOADED) return -1;
        try {
            return nativeEpisodeScore(candidate == null ? "" : candidate, candidateNumber,
                    wanted == null ? "" : wanted, wantedNumber);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The episode number parsed from a name, -1 when none, -2 for a Java fallback. */
    public static int episodeNumber(String text) {
        if (!LOADED) return -2;
        try {
            return nativeEpisodeNumber(text == null ? "" : text);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** 1 for an M3U playlist, 0 for a text playlist, -1 for a Java fallback. */
    public static int liveIsM3u(String text) {
        if (!LOADED) return -1;
        try {
            return nativeLiveIsM3u(text == null ? "" : text);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A `key="value"` attribute, empty when absent, or null for a Java fallback. */
    public static String liveExtractAttr(String line, String key) {
        if (!LOADED) return null;
        try {
            return nativeLiveExtractAttr(line == null ? "" : line, key == null ? "" : key);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The channel name after the last usable comma, empty when absent, or null for a Java fallback. */
    public static String liveExtractName(String line) {
        if (!LOADED) return null;
        try {
            return nativeLiveExtractName(line == null ? "" : line);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Keyword extraction; keywords are separated by a newline, or null for a Java fallback. */
    public static String liveExtractKeyword(String line, String keywords) {
        if (!LOADED) return null;
        try {
            return nativeLiveExtractKeyword(line == null ? "" : line, keywords == null ? "" : keywords);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when both source and display reach 59 fps, 0 when not, -1 for a Java fallback. */
    public static int frameSupports60(float sourceFps, float displayRefreshHz) {
        if (!LOADED) return -1;
        try {
            return nativeFrameSupports60(sourceFps, displayRefreshHz);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The first likely rate limit, or null for a Java fallback. */
    public static String frameRateStatus(float sourceFps, float displayRefreshHz, long renderedPerSecond) {
        if (!LOADED) return null;
        try {
            return nativeFrameRateStatus(sourceFps, displayRefreshHz, renderedPerSecond);
        } catch (Throwable error) {
            return null;
        }
    }

    /** One sampled counter delta plus the advanced state, or null for a Java fallback. */
    public static String frameSample(String input) {
        if (!LOADED) return null;
        try {
            return nativeFrameSample(input == null ? "{}" : input);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 for the fixed success messages, 0 for anything else, -1 for a Java fallback. */
    public static int responseSuccess(String message) {
        if (!LOADED) return -1;
        try {
            return nativeResponseSuccess(message == null ? "" : message);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the decoded JSON `error` field is meaningful, 0 when not, -1 for a Java fallback. */
    public static int responseIsError(String value) {
        if (!LOADED) return -1;
        try {
            return nativeResponseIsError(value == null ? "null" : value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A validated player URL result, or null for a Java fallback. */
    public static String responsePlayableUrl(String value) {
        if (!LOADED) return null;
        try {
            return nativeResponsePlayableUrl(value == null ? "null" : value);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the message is an explicit search stop, 0 when not, -1 for a Java fallback. */
    public static int searchFailureExplicitStop(String message) {
        if (!LOADED) return -1;
        try {
            return nativeSearchFailureExplicitStop(message == null ? "" : message);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the message is the runner's own `Timed out` deadline, 0 when not, -1 on fallback. */
    public static int searchFailureDeadline(String message) {
        if (!LOADED) return -1;
        try {
            return nativeSearchFailureDeadline(message == null ? "" : message);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the message is a transport timeout, 0 when not, -1 for a Java fallback. */
    public static int searchFailureTimeout(String message) {
        if (!LOADED) return -1;
        try {
            return nativeSearchFailureTimeout(message == null ? "" : message);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the TLS message is deterministic, 0 otherwise, -1 for a Java fallback. */
    public static int searchFailureTlsTerminal(String message) {
        if (!LOADED) return -1;
        try {
            return nativeSearchFailureTlsTerminal(message == null ? "" : message);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The trimmed remark label, empty for a bare zero score, or null for a Java fallback. */
    public static String vodRemarkLabel(String remarks) {
        if (!LOADED) return null;
        try {
            return nativeVodRemarkLabel(remarks == null ? "" : remarks);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the notice is the unwanted `请求异常` line, 0 when not, -1 for a Java fallback. */
    public static int noticeUnwanted(String text) {
        if (!LOADED) return -1;
        try {
            return nativeNoticeUnwanted(text == null ? "" : text);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a YouTube host, 0 when not, -1 for a Java fallback. */
    public static int extractorYoutube(String host) {
        if (!LOADED) return -1;
        try {
            return nativeExtractorYoutube(host == null ? "" : host);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a Thunder/magnet/ed2k/torrent URL, 0 when not, -1 for a Java fallback. */
    public static int extractorThunder(String url) {
        if (!LOADED) return -1;
        try {
            return nativeExtractorThunder(url == null ? "" : url);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a Force `p2p`–`p9p`/`mitv` scheme, 0 when not, -1 for a Java fallback. */
    public static int extractorForce(String scheme) {
        if (!LOADED) return -1;
        try {
            return nativeExtractorForce(scheme == null ? "" : scheme);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A scalar setting update, or null for a Java fallback. */
    public static String liveSetting(String line) {
        if (!LOADED) return null;
        try {
            return nativeLiveSetting(line == null ? "" : line);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the plugin notice is one of the audited informational lines, 0 when not, -1 on fallback. */
    public static int noticeSilent(String text) {
        if (!LOADED) return -1;
        try {
            return nativeNoticeSilent(text == null ? "" : text);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The eight-digit date, empty when absent, or null for a Java fallback. */
    public static String danmakuDate(String text) {
        if (!LOADED) return null;
        try {
            return nativeDanmakuDate(text == null ? "" : text);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The episode label number, -1 when absent, -2 for a Java fallback. */
    public static int danmakuEpisodeNumber(String text) {
        if (!LOADED) return -2;
        try {
            return nativeDanmakuEpisodeNumber(text == null ? "" : text);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** The playing episode's number, -1 when absent, -2 for a Java fallback. */
    public static int danmakuWantedNumber(String text) {
        if (!LOADED) return -2;
        try {
            return nativeDanmakuWantedNumber(text == null ? "" : text);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** The picked result index, -1 for none, -2 for a Java fallback. */
    public static int danmakuPick(String namesJson, String episode) {
        if (!LOADED) return -2;
        try {
            return nativeDanmakuPick(namesJson == null ? "[]" : namesJson, episode == null ? "" : episode);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** The numbers-only search outcome line, or null for a Java fallback. */
    public static String danmakuOutcome(String namesJson, int picked, String episode) {
        if (!LOADED) return null;
        try {
            return nativeDanmakuOutcome(namesJson == null ? "[]" : namesJson, picked, episode == null ? "" : episode);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The kept result indices after empty/duplicate filtering, or null for a Java fallback. */
    public static String danmakuSelect(String urlsJson, int limit) {
        if (!LOADED) return null;
        try {
            return nativeDanmakuSelect(urlsJson == null ? "[]" : urlsJson, limit);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The catch-up template tokens as `[{token,kind,format}]`, or null for a Java fallback. */
    public static String catchupTokens(String source) {
        if (!LOADED) return null;
        try {
            return nativeCatchupTokens(source == null ? "" : source);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The image data URI as `{mime,payload}`, `{}` when invalid, or null for a Java fallback. */
    public static String imageData(String url) {
        if (!LOADED) return null;
        try {
            return nativeImageData(url == null ? "" : url);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The repaired poster URL, or null for a Java fallback. */
    public static String posterNormalize(String url) {
        if (!LOADED) return null;
        try {
            return nativePosterNormalize(url == null ? "" : url);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The image request as `{url,headers}`, or null for a Java fallback. */
    public static String imageRequest(String url) {
        if (!LOADED) return null;
        try {
            return nativeImageRequest(url == null ? "" : url);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The subtitle archive plan as `{zip,supported,extension}`, or null for a Java fallback. */
    public static String subtitlePlan(String name, String url) {
        if (!LOADED) return null;
        try {
            return nativeSubtitlePlan(name == null ? "" : name, url == null ? "" : url);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The subtitle MIME kind, or -1 for a Java fallback. */
    public static int subtitleMime(String path) {
        if (!LOADED) return -1;
        try {
            return nativeSubtitleMime(path == null ? "" : path);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The search lane count, or -1 for a Java fallback. */
    public static int searchLanes(long totalBytes, boolean lowRam) {
        if (!LOADED) return -1;
        try {
            return nativeSearchLanes(totalBytes, lowRam);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The expanded catch-up source, or null for a Java fallback. */
    public static String catchupFormat(String source, long startMillis, long endMillis, int startOffsetSeconds, int endOffsetSeconds) {
        if (!LOADED) return null;
        try {
            return nativeCatchupFormat(source == null ? "" : source, startMillis, endMillis, startOffsetSeconds, endOffsetSeconds);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 for HLS evidence, 0 for no evidence, -1 for a Java fallback. */
    public static int hlsEvidence(String format, String url) {
        if (!LOADED) return -1;
        try {
            return nativeHlsEvidence(format == null ? "" : format, url == null ? "" : url);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a gpu-next frame failure, 0 otherwise, -1 for a Java fallback. */
    public static int mpvGpuFrameFailure(String prefix, int level, String text) {
        if (!LOADED) return -1;
        try {
            return nativeMpvGpuFrameFailure(prefix == null ? "" : prefix, level, text == null ? "" : text);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** `[windowStartMs, count, triggered, fire]`, or null for a Java fallback. */
    public static long[] mpvGpuFailureStep(boolean triggered, int count, long windowStartMs, long nowMs) {
        if (!LOADED) return null;
        try {
            return nativeMpvGpuFailureStep(triggered, count, windowStartMs, nowMs);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 for FFmpeg's HLS probe refusal, 0 otherwise, -1 for a Java fallback. */
    public static int mpvHlsProbeRefusal(int level, String text) {
        if (!LOADED) return -1;
        try {
            return nativeMpvHlsProbeRefusal(level, text == null ? "" : text);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 to retry as HLS, 0 not to retry, -1 for a Java fallback. */
    public static int mpvHlsRetryAllowed(String format, String url, boolean attempted, boolean refused) {
        if (!LOADED) return -1;
        try {
            return nativeMpvHlsRetryAllowed(format == null ? "" : format, url == null ? "" : url, attempted, refused);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The media seek increment in milliseconds, or -1 for a Java fallback. */
    public static long mediaSeekInterval(long heldMs, int repeatCount) {
        if (!LOADED) return -1;
        try {
            return nativeMediaSeekInterval(heldMs, repeatCount);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when this is a software-HEVC 4K target, 0 when not, -1 for a Java fallback. */
    public static int hevcTarget(String decoder, String mime, int width, int height) {
        if (!LOADED) return -1;
        try {
            return nativeHevcTarget(decoder == null ? "" : decoder, mime == null ? "" : mime, width, height);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the MPV fallback is allowed, 0 when not, -1 for a Java fallback. */
    public static int hevcAllowed(boolean mpvAvailable, boolean drm, String scheme) {
        if (!LOADED) return -1;
        try {
            return nativeHevcAllowed(mpvAvailable, drm, scheme == null ? "" : scheme);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the runtime ABI is ARM, 0 when not, -1 for a Java fallback. */
    public static int hevcArmRuntime(String abis) {
        if (!LOADED) return -1;
        try {
            return nativeHevcArmRuntime(abis == null ? "" : abis);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The non-negative palette index, or -1 for a Java fallback. */
    public static int colorIndex(String key, int size) {
        if (!LOADED) return -1;
        try {
            return nativeColorIndex(key == null ? "" : key, size);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the playback log line may be written, 0 when suppressed, -1 for a Java fallback. */
    public static int playbackLogAllow(boolean active, boolean errorEvent, int logged, int ordinaryLogged, long previousMs, long nowMs, long intervalMs) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackLogAllow(active, errorEvent, logged, ordinaryLogged, previousMs, nowMs, intervalMs);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The anonymous install ID for this seed, or null for a Java fallback. */
    public static String deviceIdFromSeed(byte[] seed) {
        if (!LOADED) return null;
        try {
            return nativeDeviceIdFromSeed(seed == null ? new byte[0] : seed);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The text with its last `count` units dropped, or null for a Java fallback. */
    public static String dropLast(String text, int count) {
        if (!LOADED) return null;
        try {
            return nativeDropLast(text == null ? "" : text, count);
        } catch (Throwable error) {
            return null;
        }
    }

    /** One prepared ring-log record including the final newline, or null for a Java fallback. */
    public static String ringLogRecord(String record, long segmentLimit) {
        if (!LOADED) return null;
        try {
            return nativeRingLogRecord(record == null ? "" : record, segmentLimit);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The segment file name for this timestamp and UUID, or null for a Java fallback. */
    public static String ringLogSegmentName(long timestamp, String uuid) {
        if (!LOADED) return null;
        try {
            return nativeRingLogSegmentName(timestamp, uuid == null ? "" : uuid);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the segment name matches the accepted shape, 0 when not, -1 for a Java fallback. */
    public static int ringLogSegmentValid(String name) {
        if (!LOADED) return -1;
        try {
            return nativeRingLogSegmentValid(name == null ? "" : name);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The sanitized error class name (`none`, `unknown` or the simple name), or null for a Java fallback. */
    public static String playbackLoadErrorType(boolean hasError, String simpleName) {
        if (!LOADED) return null;
        try {
            return nativePlaybackLoadErrorType(hasError, simpleName == null ? "" : simpleName);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The load observation line, or null for a Java fallback. */
    public static String playbackLoadLine(long taskId, long bytesLoaded, long durationMs, int retryCount, int dataType, int trackType, boolean wasCanceled, int httpStatus, String errorType, int logged, long suppressed) {
        if (!LOADED) return null;
        try {
            return nativePlaybackLoadLine(taskId, bytesLoaded, durationMs, retryCount, dataType, trackType, wasCanceled, httpStatus, errorType == null ? "" : errorType, logged, suppressed);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The bandwidth observation line, or null for a Java fallback. */
    public static String playbackBandwidthLine(long sampleMs, long bytes, long bitrateEstimate, int logged, long suppressed) {
        if (!LOADED) return null;
        try {
            return nativePlaybackBandwidthLine(sampleMs, bytes, bitrateEstimate, logged, suppressed);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The formatted refresh rate, or null for a Java fallback. */
    public static String formatRefreshRate(float rate) {
        if (!LOADED) return null;
        try {
            return nativeFormatRefreshRate(rate);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The next crash-upload attempt (-1 when exhausted), or -2 for a Java fallback. */
    public static int crashUploadNextAttempt(int done) {
        if (!LOADED) return -2;
        try {
            return nativeCrashUploadNextAttempt(done);
        } catch (Throwable error) {
            return -2;
        }
    }

    /** 1 when the native exit matches the trail window, 0 when not, -1 for a Java fallback. */
    public static int pluginDeathEnded(boolean nativeCrash, long trailAt, long exitAt) {
        if (!LOADED) return -1;
        try {
            return nativePluginDeathEnded(nativeCrash, trailAt, exitAt);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The sampled traffic rate in KiB/s, or -1 for a Java fallback. */
    public static long trafficKibPerSecond(long nowRxKib, long lastRxKib, long nowMs, long lastMs) {
        if (!LOADED) return -1;
        try {
            return nativeTrafficKibPerSecond(nowRxKib, lastRxKib, nowMs, lastMs);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for framework/proxy classes, 0 for names that need probing, -1 for a Java fallback. */
    public static int pluginGuardSystemOrProxy(String name) {
        if (!LOADED) return -1;
        try {
            return nativePluginGuardSystemOrProxy(name);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The non-negative preload start position, or -1 for a Java fallback. */
    public static long vodPreloadStart(long openingMs, long positionMs) {
        if (!LOADED) return -1;
        try {
            return nativeVodPreloadStart(openingMs, positionMs);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The clamped search budget in milliseconds, or -1 for a Java fallback. */
    public static long searchScopeBudget(long limitMs, long requestedMs) {
        if (!LOADED) return -1;
        try {
            return nativeSearchScopeBudget(limitMs, requestedMs);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Remaining search time in milliseconds (zero when expired), or -1 for a Java fallback. */
    public static long searchScopeRemaining(long deadlineNs, long nowNs) {
        if (!LOADED) return -1;
        try {
            return nativeSearchScopeRemaining(deadlineNs, nowNs);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The throughput in Mbps, or -1.0 for a Java fallback. */
    public static double mediaProbeMbps(long bytes, long elapsedMs) {
        if (!LOADED) return -1.0;
        try {
            return nativeMediaProbeMbps(bytes, elapsedMs);
        } catch (Throwable error) {
            return -1.0;
        }
    }

    /** 1 when the sample is HTML/JSON, 0 when it can be media, -1 for a Java fallback. */
    public static int mediaProbeRejected(String prefix, String contentType) {
        if (!LOADED) return -1;
        try {
            return nativeMediaProbeRejected(prefix, contentType);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the default sniffer accepts the URL, 0 when not, -1 for a Java fallback. */
    public static int snifferDefaultVideo(String url) {
        if (!LOADED) return -1;
        try {
            return nativeSnifferDefaultVideo(url);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Packed `(displayed count, range size)`, or -1 for a Java fallback. */
    public static long episodeRangePlan(int count) {
        if (!LOADED) return -1;
        try {
            return nativeEpisodeRangePlan(count);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The best column count among 6/4/2, or -1 for a Java fallback. */
    public static int episodeRangeColumns(int widestLabel, int gridWidth, int gap, int cardPadding) {
        if (!LOADED) return -1;
        try {
            return nativeEpisodeRangeColumns(widestLabel, gridWidth, gap, cardPadding);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Clamped and step-aligned preload cache size in MB, or -1 for a Java fallback. */
    public static int preloadSizeMb(int value) {
        if (!LOADED) return -1;
        try {
            return nativePreloadSizeMb(value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Clamped and step-aligned preload cache time in seconds, or -1 for a Java fallback. */
    public static int preloadTimeSeconds(int value) {
        if (!LOADED) return -1;
        try {
            return nativePreloadTimeSeconds(value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Bounded preload worker count, or -1 for a Java fallback. */
    public static int preloadThreads(int value) {
        if (!LOADED) return -1;
        try {
            return nativePreloadThreads(value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Bounded stored preload size, or -1 for a Java fallback. */
    public static int preloadBoundedSizeMb(int value) {
        if (!LOADED) return -1;
        try {
            return nativePreloadBoundedSizeMb(value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Bounded stored preload time, or -1 for a Java fallback. */
    public static int preloadBoundedTimeSeconds(int value) {
        if (!LOADED) return -1;
        try {
            return nativePreloadBoundedTimeSeconds(value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Quantized preload cache size in bytes, or -1 for a Java fallback. */
    public static long preloadSizeBytes(int value) {
        if (!LOADED) return -1;
        try {
            return nativePreloadSizeBytes(value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Quantized preload cache duration in milliseconds, or -1 for a Java fallback. */
    public static long preloadDurationMs(int value) {
        if (!LOADED) return -1;
        try {
            return nativePreloadDurationMs(value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The next playback-speed preset, or -1.0 for a Java fallback. */
    public static float speedNextPreset(float speed) {
        if (!LOADED) return -1.0f;
        try {
            return nativeSpeedNextPreset(speed);
        } catch (Throwable error) {
            return -1.0f;
        }
    }

    /** Preferred text-language score, or -1 for a Java fallback. */
    public static int preferredTextLanguageScore(String preferred, String preferredLanguage,
            boolean preferredChinese, boolean preferredTraditional, String language,
            String trackLanguage, boolean trackChinese, boolean trackTraditional) {
        if (!LOADED) return -1;
        try {
            return nativePreferredTextLanguageScore(preferred, preferredLanguage, preferredChinese,
                    preferredTraditional, language, trackLanguage, trackChinese, trackTraditional);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A semantic playback orientation code, or -1 for a Java fallback. */
    public static int playbackOrientationScreen(boolean portrait, boolean landscape, boolean rotation90) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackOrientationScreen(portrait, landscape, rotation90);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A semantic playback orientation code, or -1 for a Java fallback. */
    public static int playbackOrientationRotate(boolean landscape) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackOrientationRotate(landscape);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A semantic playback orientation code, or -1 for a Java fallback. */
    public static int playbackOrientationEnterFullscreen(boolean portraitVideo) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackOrientationEnterFullscreen(portraitVideo);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A semantic playback orientation code, or -1 for a Java fallback. */
    public static int playbackOrientationExitFullscreen(boolean portraitMode) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackOrientationExitFullscreen(portraitMode);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A semantic playback orientation code, or -1 for a Java fallback. */
    public static int playbackOrientationPlayer(boolean rotate, boolean allowFullUser, boolean landscape) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackOrientationPlayer(rotate, allowFullUser, landscape);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** A normalized subtitle position, or NaN for a Java fallback. */
    public static float subtitlePosition(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeSubtitlePosition(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** An MPV subtitle position, or -1.0 for a Java fallback. */
    public static double subtitleMpvPosition(float position, boolean isSet) {
        if (!LOADED) return -1.0;
        try {
            return nativeSubtitleMpvPosition(position, isSet);
        } catch (Throwable error) {
            return -1.0;
        }
    }

    /** A clamped secondary track id, or Integer.MIN_VALUE for a Java fallback. */
    public static int subtitleSecondaryTrack(int trackId) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeSubtitleSecondaryTrack(trackId);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** The external-player result action, or -1 for a Java fallback. */
    public static int externalPlaybackAction(String endBy) {
        if (!LOADED) return -1;
        try {
            return nativeExternalPlaybackAction(endBy);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the URL needs FileProvider sharing, 0 when not, -1 for a Java fallback. */
    public static int playbackFileShareUri(String url) {
        if (!LOADED) return -1;
        try {
            return nativePlaybackFileShareUri(url);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Clamped subtitle style source, or -1 for a Java fallback. */
    public static int subtitleStyleSource(int value) {
        if (!LOADED) return -1;
        try {
            return nativeSubtitleStyleSource(value);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Clamped subtitle scale, or NaN for a Java fallback. */
    public static float subtitleScale(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeSubtitleScale(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped subtitle opacity, or NaN for a Java fallback. */
    public static float subtitleOpacity(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeSubtitleOpacity(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped subtitle edge width, or NaN for a Java fallback. */
    public static float subtitleEdgeWidth(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeSubtitleEdgeWidth(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped subtitle shadow, or NaN for a Java fallback. */
    public static float subtitleShadow(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeSubtitleShadow(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped secondary-subtitle position, or NaN for a Java fallback. */
    public static float subtitleSecondaryPosition(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeSubtitleSecondaryPosition(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Bounded stored subtitle position, or NaN for a Java fallback. */
    public static float subtitleBoundedPosition(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeSubtitleBoundedPosition(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Bounded subtitle edge type, or Integer.MIN_VALUE for a Java fallback. */
    public static int subtitleEdgeType(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeSubtitleEdgeType(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Clamped danmaku text scale, or NaN for a Java fallback. */
    public static float danmakuTextScale(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuTextScale(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped danmaku transparency, or NaN for a Java fallback. */
    public static float danmakuTransparency(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuTransparency(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped danmaku shadow transparency, or NaN for a Java fallback. */
    public static float danmakuShadowTransparency(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuShadowTransparency(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped danmaku stroke multiplier, or NaN for a Java fallback. */
    public static float danmakuStrokeWidthMultiplier(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuStrokeWidthMultiplier(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped danmaku projection offset, or NaN for a Java fallback. */
    public static float danmakuProjectionOffset(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuProjectionOffset(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped danmaku projection transparency, or NaN for a Java fallback. */
    public static float danmakuProjectionTransparency(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuProjectionTransparency(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped danmaku duration, or Long.MIN_VALUE for a Java fallback. */
    public static long danmakuDurationMs(long value) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeDanmakuDurationMs(value);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** Clamped fixed-danmaku duration, or Long.MIN_VALUE for a Java fallback. */
    public static long danmakuFixedDurationMs(long value) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeDanmakuFixedDurationMs(value);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** Clamped danmaku time offset, or Long.MIN_VALUE for a Java fallback. */
    public static long danmakuTimeOffsetMs(long value) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeDanmakuTimeOffsetMs(value);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** Clamped danmaku on-screen cap, or Integer.MIN_VALUE for a Java fallback. */
    public static int danmakuMaxOnScreen(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeDanmakuMaxOnScreen(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Clamped danmaku scroll-area ratio, or NaN for a Java fallback. */
    public static float danmakuScrollAreaRatio(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuScrollAreaRatio(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped scrolling-line cap, or Integer.MIN_VALUE for a Java fallback. */
    public static int danmakuMaxScrollLines(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeDanmakuMaxScrollLines(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Clamped top-line cap, or Integer.MIN_VALUE for a Java fallback. */
    public static int danmakuMaxTopLines(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeDanmakuMaxTopLines(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Clamped bottom-line cap, or Integer.MIN_VALUE for a Java fallback. */
    public static int danmakuMaxBottomLines(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeDanmakuMaxBottomLines(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Clamped danmaku line spacing, or NaN for a Java fallback. */
    public static float danmakuLineSpacing(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuLineSpacing(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped danmaku scroll-gap ratio, or NaN for a Java fallback. */
    public static float danmakuScrollGapRatio(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuScrollGapRatio(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** TV danmaku scroll-area cap, or NaN for a Java fallback. */
    public static float danmakuTvScrollAreaRatio(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuTvScrollAreaRatio(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** TV danmaku minimum duration, or Long.MIN_VALUE for a Java fallback. */
    public static long danmakuTvDurationMs(long value) {
        if (!LOADED) return Long.MIN_VALUE;
        try {
            return nativeDanmakuTvDurationMs(value);
        } catch (Throwable error) {
            return Long.MIN_VALUE;
        }
    }

    /** TV danmaku minimum text scale, or NaN for a Java fallback. */
    public static float danmakuTvTextScale(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuTvTextScale(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** TV danmaku minimum transparency, or NaN for a Java fallback. */
    public static float danmakuTvTransparency(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeDanmakuTvTransparency(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** TV danmaku line cap, or Integer.MIN_VALUE for a Java fallback. */
    public static int danmakuTvLineCap(int lines, int max) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeDanmakuTvLineCap(lines, max);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded video-effect preset, or Integer.MIN_VALUE for a Java fallback. */
    public static int videoEffectPreset(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeVideoEffectPreset(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Clamped saturation, or NaN for a Java fallback. */
    public static float videoSaturation(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoSaturation(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped contrast, or NaN for a Java fallback. */
    public static float videoContrast(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoContrast(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped brightness, or NaN for a Java fallback. */
    public static float videoBrightness(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoBrightness(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped sharpness, or NaN for a Java fallback. */
    public static float videoSharpness(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoSharpness(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped shadow lift, or NaN for a Java fallback. */
    public static float videoShadow(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoShadow(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped gamma, or NaN for a Java fallback. */
    public static float videoGamma(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoGamma(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped hue, or NaN for a Java fallback. */
    public static float videoHue(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoHue(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Clamped temperature, or NaN for a Java fallback. */
    public static float videoTemperature(float value) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoTemperature(value);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Built-in video-effect profile values, or null for a Java fallback. */
    public static float[] videoEffectProfile(int preset) {
        if (!LOADED) return null;
        try {
            return nativeVideoEffectProfile(preset);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Video color matrix, or null for a Java fallback. */
    public static float[] videoColorMatrix(float saturation, float contrast,
                                           float brightness, float temperature) {
        if (!LOADED) return null;
        try {
            return nativeVideoColorMatrix(saturation, contrast, brightness, temperature);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Resolved card style `[kind, ratio]`, or null for a Java fallback. */
    public static float[] cardStyle(int land, int circle, float ratio) {
        if (!LOADED) return null;
        try {
            return nativeCardStyle(land, circle, ratio);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Wrapped browse index, or Integer.MIN_VALUE for a Java fallback. */
    public static int browseWrapIndex(int current, int delta, int count) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeBrowseWrapIndex(current, delta, count);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Browse item range `[from, to]`, or null for a Java fallback. */
    public static int[] browsePageRange(int page, int pageSize, int size) {
        if (!LOADED) return null;
        try {
            return nativeBrowsePageRange(page, pageSize, size);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 for a loopback HTTP error, 0 when not, -1 for a Java fallback. */
    public static int sourceRefusal(String host, int status) {
        if (!LOADED) return -1;
        try {
            return nativeSourceRefusal(host, status);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Coarse diagnostics host label, or null for a Java fallback. Host must be lowercased. */
    public static String netTraceLabel(String host) {
        if (!LOADED || host == null) return null;
        try {
            return nativeNetTraceLabel(host);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Fixed exception keyword, null if unknown, or NET_TRACE_FALLBACK when unavailable. */
    public static String netTraceReasonKeyword(String message) {
        if (!LOADED || message == null) return NET_TRACE_FALLBACK;
        try {
            return nativeNetTraceReasonKeyword(message);
        } catch (Throwable error) {
            return NET_TRACE_FALLBACK;
        }
    }

    /** Warm/cool red-channel gain, or NaN for a Java fallback. */
    public static float videoRedGain(float temperature) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoRedGain(temperature);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** Warm/cool blue-channel gain, or NaN for a Java fallback. */
    public static float videoBlueGain(float temperature) {
        if (!LOADED) return Float.NaN;
        try {
            return nativeVideoBlueGain(temperature);
        } catch (Throwable error) {
            return Float.NaN;
        }
    }

    /** 1 for neutral color parameters, 0 when not, -1 for a Java fallback. */
    public static int videoColorNoOp(float saturation, float contrast, float brightness, float temperature) {
        if (!LOADED) return -1;
        try {
            return nativeVideoColorNoOp(saturation, contrast, brightness, temperature);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for neutral tone parameters, 0 when not, -1 for a Java fallback. */
    public static int videoToneNoOp(float gamma, float hue) {
        if (!LOADED) return -1;
        try {
            return nativeVideoToneNoOp(gamma, hue);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for neutral detail parameters, 0 when not, -1 for a Java fallback. */
    public static int videoDetailNoOp(float sharpness, float shadow) {
        if (!LOADED) return -1;
        try {
            return nativeVideoDetailNoOp(sharpness, shadow);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when every effect group is neutral, 0 when not, -1 for a Java fallback. */
    public static int videoEffectNoOp(float saturation, float contrast, float brightness, float temperature,
                                      float gamma, float hue, float sharpness, float shadow) {
        if (!LOADED) return -1;
        try {
            return nativeVideoEffectNoOp(saturation, contrast, brightness, temperature, gamma, hue, sharpness, shadow);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Bounded player engine, or Integer.MIN_VALUE for a Java fallback. */
    public static int playerEngine(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativePlayerEngine(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded render backend, or Integer.MIN_VALUE for a Java fallback. */
    public static int playerRender(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativePlayerRender(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded player size preset, or Integer.MIN_VALUE for a Java fallback. */
    public static int playerSize(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativePlayerSize(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded player scale, or Integer.MIN_VALUE for a Java fallback. */
    public static int playerScale(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativePlayerScale(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded background mode, or Integer.MIN_VALUE for a Java fallback. */
    public static int playerBackground(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativePlayerBackground(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded player buffer, or Integer.MIN_VALUE for a Java fallback. */
    public static int playerBuffer(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativePlayerBuffer(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded wall count, or Integer.MIN_VALUE for a Java fallback. */
    public static int settingWall(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeSettingWall(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded wall type, or Integer.MIN_VALUE for a Java fallback. */
    public static int settingWallType(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeSettingWallType(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded site mode, or Integer.MIN_VALUE for a Java fallback. */
    public static int settingSiteMode(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeSettingSiteMode(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded sync mode, or Integer.MIN_VALUE for a Java fallback. */
    public static int settingSyncMode(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeSettingSyncMode(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded audio-effect preset, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioEffectPreset(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioEffectPreset(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded audio stability, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioStability(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioStability(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded dialogue enhancement, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioDialogue(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioDialogue(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded audio boost, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioBoost(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioBoost(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded audio preamp, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioPreamp(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioPreamp(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded center gain, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioCenterGain(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioCenterGain(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded channel balance, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioBalance(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioBalance(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** Bounded audio channel mode, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioChannelMode(int value) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioChannelMode(value);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** 1 for auto channel mode, 0 when not, -1 for a Java fallback. */
    public static int audioChannelIsAuto(int mode) {
        if (!LOADED) return -1;
        try {
            return nativeAudioChannelIsAuto(mode);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the channel mode supports balance, 0 when not, -1 for a Java fallback. */
    public static int audioChannelCanBalance(int mode) {
        if (!LOADED) return -1;
        try {
            return nativeAudioChannelCanBalance(mode);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the channel count is supported, 0 when not, -1 for a Java fallback. */
    public static int audioChannelAvailableCount(int channelCount) {
        if (!LOADED) return -1;
        try {
            return nativeAudioChannelAvailableCount(channelCount);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the mode is available, 0 when not, -1 for a Java fallback. */
    public static int audioChannelAvailable(int mode, int channelCount) {
        if (!LOADED) return -1;
        try {
            return nativeAudioChannelAvailable(mode, channelCount);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Resolved channel mode, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioChannelResolve(int mode, int channelCount) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioChannelResolve(mode, channelCount);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** 1 when the channel layout can be clipped, 0 when not, -1 for a Java fallback. */
    public static int audioChannelCanClip(int mode, int channelCount) {
        if (!LOADED) return -1;
        try {
            return nativeAudioChannelCanClip(mode, channelCount);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Snapped equalizer level, or Integer.MIN_VALUE for a Java fallback. */
    public static int audioBandSnapToStep(int level, int minLevel, int maxLevel, int stepSize) {
        if (!LOADED) return Integer.MIN_VALUE;
        try {
            return nativeAudioBandSnapToStep(level, minLevel, maxLevel, stepSize);
        } catch (Throwable error) {
            return Integer.MIN_VALUE;
        }
    }

    /** `[balance, preamp, positiveBandGain]`, or null for a Java fallback. */
    public static int[] audioEffectDerived(int balance, int mode, int preamp, short[] levels) {
        if (!LOADED || levels == null) return null;
        try {
            return nativeAudioEffectDerived(balance, mode, preamp, levels);
        } catch (Throwable error) {
            return null;
        }
    }

    /** `[start, end, length, valid, requested]`, or null for a Java fallback. */
    public static long[] httpRange(long fileLen, String rangeHeader, String ifRange, String etag) {
        if (!LOADED || etag == null) return null;
        try {
            return nativeHttpRange(fileLen, rangeHeader, ifRange, etag);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 for a safe upload/folder name, 0 when rejected, -1 for a Java fallback. */
    public static int localValidName(String name) {
        if (!LOADED) return -1;
        try {
            return nativeLocalValidName(name);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 for a loopback remote address, 0 when remote/missing, -1 for a Java fallback. */
    public static int localLoopbackAddress(String address) {
        if (!LOADED) return -1;
        try {
            return nativeLocalLoopbackAddress(address);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** Computed preset levels, or null for a Java fallback. */
    public static short[] audioPresetLevels(int preset, int minLevel, int maxLevel, int[] centerMilliHz) {
        if (!LOADED || centerMilliHz == null) return null;
        try {
            return nativeAudioPresetLevels(preset, minLevel, maxLevel, centerMilliHz);
        } catch (Throwable error) {
            return null;
        }
    }

    /** The danmaku response plan, or null for a Java fallback. */
    public static String danmakuResponsePlan(long contentLength, String contentType) {
        if (!LOADED) return null;
        try {
            return nativeDanmakuResponsePlan(contentLength, contentType);
        } catch (Throwable error) {
            return null;
        }
    }

    /** 1 when the chunk crosses the cap, 0 when it fits, -1 for a Java fallback. */
    public static int danmakuChunkOver(long total, long count) {
        if (!LOADED) return -1;
        try {
            return nativeDanmakuChunkOver(total, count);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** 1 when the plain substring matches, -1 when Java must compile the regex. */
    public static int catchupMatch(String url, String regex) {
        if (!LOADED || url == null || regex == null) return -1;
        try {
            return nativeCatchupMatch(url, regex);
        } catch (Throwable error) {
            return -1;
        }
    }

    /** The URL with its catch-up suffix, or null when Java must parse the URI. */
    public static String catchupAppend(String url, String result) {
        if (!LOADED || url == null || result == null) return null;
        try {
            return nativeCatchupAppend(url, result);
        } catch (Throwable error) {
            return null;
        }
    }

    public static final class DigestChallenge {
        public String realm;
        public String nonce;
        public String opaque;
        public String qop;
    }

    /** Parsed Digest challenge with qop already selected, or null for a Java fallback. */
    public static DigestChallenge authDigestChallenge(String challenge) {
        if (!LOADED) return null;
        try {
            String json = nativeAuthDigestChallenge(challenge);
            return json == null ? null : new Gson().fromJson(json, DigestChallenge.class);
        } catch (Throwable error) {
            return null;
        }
    }

    /** String to hash for a Digest response, or null for a Java fallback. */
    public static String authDigestInput(String ha1, String ha2, String nonce, String nc, String cnonce, String qop) {
        if (!LOADED) return null;
        try {
            return nativeAuthDigestInput(ha1, ha2, nonce, nc, cnonce, qop);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Complete Digest Authorization header, or null for a Java fallback. */
    public static String authDigestHeader(String username, String realm, String nonce, String uri, String nc,
                                          String cnonce, String qop, String response, String opaque) {
        if (!LOADED) return null;
        try {
            return nativeAuthDigestHeader(username, realm, nonce, uri, nc, cnonce, qop, response, opaque);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Configuration script-path repair, or null for a Java fallback. */
    public static String configDecodeFix(String url, String data) {
        if (!LOADED) return null;
        try {
            return nativeConfigDecodeFix(url, data);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Text after the first base64-payload marker, or null for a Java fallback. */
    public static String configDecodeExtract(String data) {
        if (!LOADED) return null;
        try {
            return nativeConfigDecodeExtract(data);
        } catch (Throwable error) {
            return null;
        }
    }

    /** Zero-padded 16-character block, or null for a Java fallback. */
    public static String configDecodePad(String key) {
        if (!LOADED) return null;
        try {
            return nativeConfigDecodePad(key);
        } catch (Throwable error) {
            return null;
        }
    }

    public static String selfTest() {
        if (!LOADED) return "{\"error\":\"unavailable\"}";
        try {
            return nativeSelfTest();
        } catch (Throwable error) {
            return "{\"error\":\"" + error.getClass().getSimpleName() + "\"}";
        }
    }

    private static native String nativeDiscoveryScanStep(int emptyRounds, int before, int after, boolean more);

    private static native String nativeSourcePageStep(int next, boolean exhausted, boolean empty, boolean added, int pageCount);

    private static native String nativeFollowEpisodeKey(String name, String url, int unknown);

    private static native String nativeTitleSlots(String title, String readings);

    private static native String nativeTitlePrefix(String title, int count);

    private static native int nativeTitleIndex(String slots, String query);

    private static native String nativeHotDouban(String body);

    private static native String nativeHot360(String body, int category);

    private static native int nativeFollowDue(boolean hasEntry, int count, long checked, long now);

    private static native String nativeFollowChecked(int previous, int count);

    private static native int nativeFollowSeen(int previous, int count);

    private static native int nativeFollowAnnounced(int entryCount, int deliveredCount);

    private static native String nativeFollowNotice(int updates, String firstName);

    private static native int nativeFollowTitleAllowed(boolean sitePresent, String vodId);

    private static native int nativeFollowRecent(long createTime, long oldest, String name, String remarks);

    private static native String nativeSourceOrder(String input);

    private static native String nativeRoundSummary(String input);

    private static native String nativeRoundError(String names);

    private static native String nativeShortDramaMatch(String entries, String query, int limit);

    private static native String nativeShortDramaSearchTerm(String title, String query, String initials, String pinyin);

    private static native int nativeShortDramaContains(String title, String query, String initials, String pinyin);

    private static native int nativeContentAdult(String values);

    private static native int nativeContentAdultAge(String key, String label, String values);

    private static native int nativeContentMovie(String label);

    private static native int nativeContentTelevision(String label);

    private static native int nativeContentVariety(String label);

    private static native int nativeContentMetadata(String metadata);

    private static native int nativeDiscoveryMatchesText(String selected, String labels);

    private static native int nativeDiscoveryHasGenre(String labels);

    private static native int nativeDiscoveryRegionMatches(String selected, String metadata);

    private static native int nativeDiscoveryYearMatches(String selected, String metadata);

    private static native int nativeDiscoverySortEquivalent(String selected, String label, String value);

    private static native int nativeDiscoveryTextEquivalent(String left, String right);

    private static native int nativeDiscoveryRegionEquivalent(String left, String right);

    private static native int nativeDiscoveryYearEquivalent(String left, String right);

    private static native String nativeDiscoveryCategoryRegion(String name);

    private static native String nativeDiscoveryPlan(String stateJson, String categoriesJson, boolean adultSite);

    private static native int nativeDiscoveryAccept(String inputJson);

    private static native String nativeDiscoveryCatalogRequests(String stateJson, int page);

    private static native int nativeDiscoveryCatalogRefused(int code);

    private static native long nativeDiscoveryCatalogBlockedUntil(long now);

    private static native int nativeDiscoveryCatalogFallback(boolean hasFallback, long now, long blockedUntil);

    private static native int nativeAiDramaSelectionRestorable(String catalogJson, String scope, String saved);

    private static native int nativeAiDramaSameQuery(String firstJson, String secondJson);

    private static native int nativeAiDramaNativeEligible(String catalogJson, String scope, String saved);

    private static native int nativeAiDramaDefaultEligible(String saved);

    private static native String nativeAiDramaPageStep(int next, int unproductive, int pageCount, boolean added);

    private static native String nativeAiDramaStateNew(String catalogJson, String scope);

    private static native String nativeAiDramaStateSelect(String catalogJson, String stateJson, String key, String value);

    private static native String nativeAiDramaStateRestore(String catalogJson, String stateJson, String saved);

    private static native String nativeAiDramaStateSerialize(String stateJson);

    private static native String nativeAiDramaStateTypeOnly(String saved);

    private static native String nativeAiDramaCatalogNormalize(String rawJson);

    private static native String nativeAiDramaCacheGet(String policyJson, long scope, String signature, long now);

    private static native String nativeAiDramaCachePut(String policyJson, long scope, String signature, boolean retained, long now);

    private static native String nativeAiDramaCacheReset();

    private static native long nativeSourceDiscoveryBudgetMillis(long timeout);

    private static native int nativeSourceDiscoveryRetryAvailable(int attempts);

    private static native int nativeSourceDiscoveryRetryStart(boolean manual, int attempts);

    private static native String nativeSourceDiscoveryCacheGet(long revision, long scope, boolean present);

    private static native String nativeSourceDiscoveryCachePut(long revision, long scope);

    private static native String nativeSourceDiscoveryCategories(String rawJson);

    private static native String nativeAiDramaSignature(String key, int type, String api, String ext,
                                                        String jar, String categories, String header);

    private static native int nativeAiDramaNoResults(String messagesJson);

    private static native String nativeDiscoveryStateNew(String groupsJson);

    private static native String nativeDiscoveryStateSelect(String groupsJson, String valuesJson, String key, String value);

    private static native String nativeDiscoveryStateRestore(String groupsJson, String valuesJson, String saved);

    private static native String nativeDiscoveryStateSerialize(String valuesJson);

    private static native String nativeDiscoveryParse(String body);

    private static native int nativeDiscoveryHasMore(int total, int rawCount, int start, int pageSize);

    private static native int nativeSearchRank(String candidate, String target);

    private static native int nativeSearchLongestOverlap(String candidate, String query);

    private static native int nativeSearchSeasonNumber(String value);

    private static native int nativeSearchAccepts(int score);

    private static native String nativeSearchWithoutQuality(String value);

    private static native String nativeSearchStripDecorations(String source, String target, String normalizedSource);

    private static native String nativeSearchDecoratedYear(String source, String target, String normalizedSource);

    private static native String nativeSearchStatus(int completed, int total, int hits, int failed, String lastError);

    private static native String nativeSearchRound(String input);

    private static native String nativePosterTotalEpisodes(String remarks);

    private static native String nativePosterEpisodes(String remarks);

    private static native String nativePosterHistory(String remarks);

    private static native String nativePosterWatched(long position, long duration);

    private static native String nativePosterRating(String remarks, String score);

    private static native String nativePosterSource(String name, String key);

    private static native String nativePosterText(String remarks, String score);

    private static native int nativeEpisodeSeason(String name);

    private static native int nativeEpisodeScore(String candidate, int candidateNumber, String wanted, int wantedNumber);

    private static native int nativeEpisodeNumber(String text);

    private static native int nativeLiveIsM3u(String text);

    private static native String nativeLiveExtractAttr(String line, String key);

    private static native String nativeLiveExtractName(String line);

    private static native String nativeLiveExtractKeyword(String line, String keywords);

    private static native int nativeFrameSupports60(float sourceFps, float displayRefreshHz);

    private static native String nativeFrameRateStatus(float sourceFps, float displayRefreshHz, long renderedPerSecond);

    private static native String nativeFrameSample(String input);

    private static native int nativeResponseSuccess(String message);

    private static native int nativeResponseIsError(String value);

    private static native String nativeResponsePlayableUrl(String value);

    private static native int nativeSearchFailureExplicitStop(String message);

    private static native int nativeSearchFailureDeadline(String message);

    private static native int nativeSearchFailureTimeout(String message);

    private static native int nativeSearchFailureTlsTerminal(String message);

    private static native String nativeVodRemarkLabel(String remarks);

    private static native int nativeNoticeUnwanted(String text);

    private static native int nativeExtractorYoutube(String host);

    private static native int nativeExtractorThunder(String url);

    private static native int nativeExtractorForce(String scheme);

    private static native String nativeLiveSetting(String line);

    private static native int nativeNoticeSilent(String text);

    private static native String nativeDanmakuDate(String text);

    private static native int nativeDanmakuEpisodeNumber(String text);

    private static native int nativeDanmakuWantedNumber(String text);

    private static native int nativeDanmakuPick(String namesJson, String episode);

    private static native String nativeDanmakuOutcome(String namesJson, int picked, String episode);

    private static native String nativeDanmakuSelect(String urlsJson, int limit);

    private static native String nativeCatchupTokens(String source);

    private static native String nativeImageData(String url);

    private static native String nativePosterNormalize(String url);

    private static native String nativeImageRequest(String url);

    private static native String nativeSubtitlePlan(String name, String url);

    private static native int nativeSubtitleMime(String path);

    private static native int nativeSearchLanes(long totalBytes, boolean lowRam);

    private static native String nativeCatchupFormat(String source, long startMillis, long endMillis, int startOffsetSeconds, int endOffsetSeconds);

    private static native int nativeHlsEvidence(String format, String url);

    private static native int nativeMpvGpuFrameFailure(String prefix, int level, String text);

    private static native long[] nativeMpvGpuFailureStep(boolean triggered, int count,
                                                         long windowStartMs, long nowMs);

    private static native int nativeMpvHlsProbeRefusal(int level, String text);

    private static native int nativeMpvHlsRetryAllowed(String format, String url,
                                                       boolean attempted, boolean refused);

    private static native long nativeMediaSeekInterval(long heldMs, int repeatCount);

    private static native int nativeHevcTarget(String decoder, String mime, int width, int height);

    private static native int nativeHevcAllowed(boolean mpvAvailable, boolean drm, String scheme);

    private static native int nativeHevcArmRuntime(String abis);

    private static native int nativeColorIndex(String key, int size);

    private static native int nativePlaybackLogAllow(boolean active, boolean error, int logged, int ordinaryLogged, long previousMs, long nowMs, long intervalMs);

    private static native String nativeDeviceIdFromSeed(byte[] seed);

    private static native String nativeDropLast(String text, int count);

    private static native String nativeRingLogRecord(String record, long segmentLimit);

    private static native String nativeRingLogSegmentName(long timestamp, String uuid);

    private static native int nativeRingLogSegmentValid(String name);

    private static native String nativePlaybackLoadErrorType(boolean hasError, String simpleName);

    private static native String nativePlaybackLoadLine(long taskId, long bytesLoaded, long durationMs, int retryCount, int dataType, int trackType, boolean wasCanceled, int httpStatus, String errorType, int logged, long suppressed);

    private static native String nativePlaybackBandwidthLine(long sampleMs, long bytes, long bitrateEstimate, int logged, long suppressed);

    private static native String nativeFormatRefreshRate(float rate);

    private static native int nativeCrashUploadNextAttempt(int done);

    private static native int nativePluginDeathEnded(boolean nativeCrash, long trailAt, long exitAt);

    private static native long nativeTrafficKibPerSecond(long nowRxKib, long lastRxKib, long nowMs, long lastMs);

    private static native int nativePluginGuardSystemOrProxy(String name);

    private static native long nativeVodPreloadStart(long openingMs, long positionMs);

    private static native long nativeSearchScopeBudget(long limitMs, long requestedMs);

    private static native long nativeSearchScopeRemaining(long deadlineNs, long nowNs);

    private static native double nativeMediaProbeMbps(long bytes, long elapsedMs);

    private static native int nativeMediaProbeRejected(String prefix, String contentType);

    private static native int nativeSnifferDefaultVideo(String url);

    private static native long nativeEpisodeRangePlan(int count);

    private static native int nativeEpisodeRangeColumns(int widestLabel, int gridWidth, int gap, int cardPadding);

    private static native int nativePreloadSizeMb(int value);

    private static native int nativePreloadTimeSeconds(int value);

    private static native int nativePreloadThreads(int value);

    private static native int nativePreloadBoundedSizeMb(int value);

    private static native int nativePreloadBoundedTimeSeconds(int value);

    private static native long nativePreloadSizeBytes(int value);

    private static native long nativePreloadDurationMs(int value);

    private static native float nativeSpeedNextPreset(float speed);

    private static native int nativePreferredTextLanguageScore(String preferred, String preferredLanguage,
            boolean preferredChinese, boolean preferredTraditional, String language,
            String trackLanguage, boolean trackChinese, boolean trackTraditional);

    private static native int nativePlaybackOrientationScreen(boolean portrait, boolean landscape, boolean rotation90);

    private static native int nativePlaybackOrientationRotate(boolean landscape);

    private static native int nativePlaybackOrientationEnterFullscreen(boolean portraitVideo);

    private static native int nativePlaybackOrientationExitFullscreen(boolean portraitMode);

    private static native int nativePlaybackOrientationPlayer(boolean rotate, boolean allowFullUser, boolean landscape);

    private static native float nativeSubtitlePosition(float value);

    private static native double nativeSubtitleMpvPosition(float position, boolean isSet);

    private static native int nativeSubtitleSecondaryTrack(int trackId);

    private static native int nativeExternalPlaybackAction(String endBy);

    private static native int nativePlaybackFileShareUri(String url);

    private static native int nativeSubtitleStyleSource(int value);

    private static native float nativeSubtitleScale(float value);

    private static native float nativeSubtitleOpacity(float value);

    private static native float nativeSubtitleEdgeWidth(float value);

    private static native float nativeSubtitleShadow(float value);

    private static native float nativeSubtitleSecondaryPosition(float value);

    private static native float nativeSubtitleBoundedPosition(float value);

    private static native int nativeSubtitleEdgeType(int value);

    private static native float nativeDanmakuTextScale(float value);

    private static native float nativeDanmakuTransparency(float value);

    private static native float nativeDanmakuShadowTransparency(float value);

    private static native float nativeDanmakuStrokeWidthMultiplier(float value);

    private static native float nativeDanmakuProjectionOffset(float value);

    private static native float nativeDanmakuProjectionTransparency(float value);

    private static native long nativeDanmakuDurationMs(long value);

    private static native long nativeDanmakuFixedDurationMs(long value);

    private static native long nativeDanmakuTimeOffsetMs(long value);

    private static native int nativeDanmakuMaxOnScreen(int value);

    private static native float nativeDanmakuScrollAreaRatio(float value);

    private static native int nativeDanmakuMaxScrollLines(int value);

    private static native int nativeDanmakuMaxTopLines(int value);

    private static native int nativeDanmakuMaxBottomLines(int value);

    private static native float nativeDanmakuLineSpacing(float value);

    private static native float nativeDanmakuScrollGapRatio(float value);

    private static native float nativeDanmakuTvScrollAreaRatio(float value);

    private static native long nativeDanmakuTvDurationMs(long value);

    private static native float nativeDanmakuTvTextScale(float value);

    private static native float nativeDanmakuTvTransparency(float value);

    private static native int nativeDanmakuTvLineCap(int lines, int max);

    private static native int nativeVideoEffectPreset(int value);

    private static native float nativeVideoSaturation(float value);

    private static native float nativeVideoContrast(float value);

    private static native float nativeVideoBrightness(float value);

    private static native float nativeVideoSharpness(float value);

    private static native float nativeVideoShadow(float value);

    private static native float nativeVideoGamma(float value);

    private static native float nativeVideoHue(float value);

    private static native float nativeVideoTemperature(float value);

    private static native float[] nativeVideoEffectProfile(int preset);

    private static native float[] nativeVideoColorMatrix(float saturation, float contrast,
                                                         float brightness, float temperature);

    private static native float[] nativeCardStyle(int land, int circle, float ratio);

    private static native int nativeBrowseWrapIndex(int current, int delta, int count);

    private static native int[] nativeBrowsePageRange(int page, int pageSize, int size);

    private static native int nativeSourceRefusal(String host, int status);

    private static native String nativeNetTraceLabel(String host);

    private static native String nativeNetTraceReasonKeyword(String message);

    private static native float nativeVideoRedGain(float temperature);

    private static native float nativeVideoBlueGain(float temperature);

    private static native int nativeVideoColorNoOp(float saturation, float contrast, float brightness, float temperature);

    private static native int nativeVideoToneNoOp(float gamma, float hue);

    private static native int nativeVideoDetailNoOp(float sharpness, float shadow);

    private static native int nativeVideoEffectNoOp(float saturation, float contrast, float brightness, float temperature,
                                                    float gamma, float hue, float sharpness, float shadow);

    private static native int nativePlayerEngine(int value);

    private static native int nativePlayerRender(int value);

    private static native int nativePlayerSize(int value);

    private static native int nativePlayerScale(int value);

    private static native int nativePlayerBackground(int value);

    private static native int nativePlayerBuffer(int value);

    private static native int nativeSettingWall(int value);

    private static native int nativeSettingWallType(int value);

    private static native int nativeSettingSiteMode(int value);

    private static native int nativeSettingSyncMode(int value);

    private static native int nativeAudioEffectPreset(int value);

    private static native int nativeAudioStability(int value);

    private static native int nativeAudioDialogue(int value);

    private static native int nativeAudioBoost(int value);

    private static native int nativeAudioPreamp(int value);

    private static native int nativeAudioCenterGain(int value);

    private static native int nativeAudioBalance(int value);

    private static native int nativeAudioChannelMode(int value);

    private static native int nativeAudioChannelIsAuto(int mode);

    private static native int nativeAudioChannelCanBalance(int mode);

    private static native int nativeAudioChannelAvailableCount(int channelCount);

    private static native int nativeAudioChannelAvailable(int mode, int channelCount);

    private static native int nativeAudioChannelResolve(int mode, int channelCount);

    private static native int nativeAudioChannelCanClip(int mode, int channelCount);

    private static native int nativeAudioBandSnapToStep(int level, int minLevel, int maxLevel,
                                                        int stepSize);

    private static native int[] nativeAudioEffectDerived(int balance, int mode, int preamp,
                                                         short[] levels);

    private static native long[] nativeHttpRange(long fileLen, String rangeHeader, String ifRange,
                                                 String etag);

    private static native int nativeLocalValidName(String name);

    private static native int nativeLocalLoopbackAddress(String address);

    private static native short[] nativeAudioPresetLevels(int preset, int minLevel, int maxLevel, int[] centerMilliHz);

    private static native String nativeDanmakuResponsePlan(long contentLength, String contentType);

    private static native int nativeDanmakuChunkOver(long total, long count);

    private static native int nativeCatchupMatch(String url, String regex);

    private static native String nativeCatchupAppend(String url, String result);

    private static native String nativeVersion();

    private static native String nativeParseConfig(String json);

    private static native String nativeDetectHdr(String json);

    private static native String nativeResolveUrl(String base, String reference);

    private static native int nativeFindProxy(String host, String rulesJson);

    private static native String nativeFindUserInfo(String host, String scheme, String endpointsJson);

    private static native String nativeResolveDns(String host, String rulesJson);

    private static native String nativeFindHeaders(String host, String rulesJson);

    private static native String nativeRedirectAction(String inputJson);

    private static native int nativeQualityRank(String label);

    private static native int nativeHighestQuality(String labelsJson, int sourceDefault);

    private static native int nativeNextLine(String inputJson);

    private static native String nativeRetryTake(String inputJson);

    private static native long nativeRetryReady(long readyAt, long now);

    private static native String nativeSkipNormalize(long openingMs, long endingMs, long durationMs);

    private static native long nativeSkipStart(long positionMs, long openingMs, long endingMs, long durationMs);

    private static native int nativeSkipAdvance(long positionMs, long durationMs, long openingMs, long endingMs);

    private static native int nativeHistoryIsSkipLine(String skipFlag, String vodFlag);

    private static native int nativeHistoryCarrySkip(String skipFlag, String sourceSite, String targetSite, long opening, long ending);

    private static native int nativeHistoryShouldMerge(String currentKey, long currentDuration, String otherKey, long otherDuration, boolean force);

    private static native int nativeHistoryCanSave(long position, long duration);

    private static native int nativeHistoryCanScheduleSave(long now, long saveTime);

    private static native int nativeCacheValid(int savedVersion, int expectedVersion, long savedAt, long now, long ttlMs,
                                               boolean configMatches, boolean keyMatches, boolean idMatches);

    private static native int nativeCachePruneExcess(int total, int maxTitles);

    private static native long nativePluginMissingKeepMs();

    private static native long nativePluginLethalKeepMs();

    private static native long nativeJarVerifiedKeepMs();

    private static native int nativePluginMissingMax();

    private static native int nativePluginLethalMax();

    private static native int nativePluginCacheFresh(long storedAt, long now, long keepMs);

    private static native int nativePluginCacheEvictions(int total, int maxEntries);

    private static native int nativePluginKind(String api);

    private static native int nativeDexHeader(byte[] header);

    private static native String nativePluginApiLabel(String api);

    private static native String nativeJarSpec(String spec);

    private static native int nativeChecksumValid(String text);

    private static native String nativeSpiderClass(String api);

    private static native String nativeShortKey(String key);

    private static native int nativeJarSource(String address);

    private static native int nativePluginAbiMismatch(String detail);

    private static native String nativeJsFailure(String message);

    private static native String nativeVodFlags(String playFrom, String playUrl);

    private static native String nativeEpisodeEntries(String urls);

    private static native int nativeEpisodeSelect(String names, String numbers, String remarks, boolean nearest);

    private static native String nativeEpisodeMerge(String keptNames, String freshNames, String freshUrls, int playing, boolean rev);

    private static native String nativeSearchOrder(String ids, String titles, String keyword, String penalties, int limit);

    private static native int nativeRankScore(String title, String keyword);

    private static native String nativeSelectUpdate(String requestJson);

    private static native int nativeVersionNewer(String candidate, String current);

    private static native int nativeVersionMandatory(String minimum, String release, String current);

    private static native String nativeReleaseNotes(String text);

    private static native String nativeMirrorBase(String value);

    private static native String nativeMirrorAsset(String base, String githubUrl);

    private static native int nativeMirrorOwns(String base, String url);

    private static native long nativeStorageRequired(long packageBytes);

    private static native int nativeStorageEnough(long available, long packageBytes);

    private static native String nativeUpdateHttpValidate(String url);

    private static native int nativeUpdateHttpIsRedirect(int code);

    private static native String nativeUpdateHttpApiError(String host, int code, String remaining, String retryAfter);

    private static native int nativeStorageCacheFile(String name);

    private static native int nativeStorageCacheExpired(long now, long modified);

    private static native String nativeMaintenanceValidate(String url, boolean debug);

    private static native String nativeMaintenanceTextError(int status, boolean hasBody);

    private static native int nativeMaintenanceReadOverBudget(int read, int chunk, int cap);

    private static native String nativeCrashTrailName(String value);

    private static native String nativeCrashTrailPack(String value);

    private static native int nativeCrashTrailNewestStart(int total);

    private static native long nativeCrashTrailAge(long exitTime, long at);

    private static native long nativeSourceBenchRemaining(long until, long now);

    private static native int nativeSourceBenchFailedRound(int rounds);

    private static native long nativeSourceBenchRestUntil(long now);

    private static native int nativeSourceWarmupSkip(boolean onHome, boolean ready, boolean warmed);

    private static native int nativeSourceWarmupSearchAllowed(boolean lowRam, long totalMem);

    private static native long nativeSourceWarmupRecentCutoff(long now);

    private static native int nativeSearchPageBlocked(boolean keyEmpty, boolean loading,
                                                      boolean exhausted, boolean failed, boolean retry);

    private static native int nativeSearchScanBlocked(boolean scanning, int emptyScans);

    private static native int nativeSearchScrollBlocked(boolean force, boolean nearEnd);

    private static native int nativeSearchRetryAllowed(int attempt);

    private static native long nativeSearchRetryDelay(int attempt);

    private static native String nativeSourceIdentity(String json);

    private static native int nativeWeatherValidCoordinates(double latitude, double longitude);

    private static native int nativeWeatherChinese(String country);

    private static native String nativeWeatherLanguage(String country);

    private static native String nativeWeatherBare(String name);

    private static native String nativeWeatherDisplayCity(String city, String country, boolean hasHan);

    private static native int nativeWeatherSameArea(double latitude, double longitude, double lat, double lon);

    private static native String nativeWeatherIpip(String json);

    private static native String nativeWeatherPick(String json, String province, String city);

    private static native int nativeSourceUrlStatus(String input);

    private static native int nativeSourceNameStatus(String name);

    private static native int nativeSourceMetadataName(String name);

    private static native String nativeSourceFallback(String url);

    private static native String nativeDriveFamily(String flag);

    private static native int nativeDriveExpired(String message);

    private static native int nativeDriveMissing(String message);

    private static native String nativeDriveLoginNeeded(String flag, String said, boolean missing);

    private static native String nativeDriveLoginText(String json);

    private static native String nativeDriveStatusText(String name, boolean scanned, boolean failing, boolean known);

    private static native int nativeDriveFailedCount(int current, boolean ok);

    private static native int nativeDriveEntryFirst(boolean savedNull, boolean needsScan, boolean savedScanned,
                                                    boolean firstScanned);

    private static native int nativeWeatherKind(int code);

    private static native String nativeWeatherDescribe(int code);

    private static native int nativeWeatherFromWwo(int code);

    private static native int nativeWeatherDaylight(double latitude, double longitude, long utcMillis);

    private static native String nativeWeatherWttr(String json);

    private static native int nativeSourceGateWait(boolean configuredEmpty);

    private static native int nativeSourceSearchable(int flag);

    private static native int nativeSourceAutomaticName(String name);

    private static native int nativeSourceUsableName(String name);

    private static native int nativeSourceMetadataTooLarge(int bytes);

    private static native int nativeCloudChooseIndex(String labelsJson, boolean quark, boolean baidu);

    private static native int nativeCloudRepeatBlocked(long lastPick, long now, long window);

    private static native String nativeCloudWaitUpdate(boolean showing, long total, long since, long now);

    private static native long nativeCloudPaused(long total, long since, long now);

    private static native int nativeCacheUpdateVersion(String name);

    private static native int nativeCacheInstalledUpdate(int version, int running);

    private static native String nativeCachePluginStem(String name);

    private static native int nativeCachePluginExpired(long newest, long now, boolean staging);

    private static native int nativeCacheOlderThan(long modified, long cutoff);

    private static native int nativeLogDeviceInfoValid(String value);

    private static native int nativeLogDeviceIdValid(String value);

    private static native String nativeLogRejectedMessage(int status, String reason);

    private static native String nativeLogReason(String text);

    private static native int nativeLogReceiptValid(boolean persisted, String batchId, String receiptBatch,
                                                    long sent, long receiptBytes, String digest,
                                                    String receiptSha, String reportId);

    private static native int nativeUpdateMirrorTooSlow(long elapsedMs, long bytes);

    private static native long nativeUpdateKbps(long bytes, long ms);

    private static native String nativeLogSanitize(String value);

    private static native String nativeCrashSummary(String payload);

    private static native String nativeCrashTombstone(byte[] data);

    private static native String nativeExternalPkg(String name);

    private static native String nativeExternalKeyName(String code);

    private static native String nativeExternalKeyDetail(String code, boolean media, boolean virtualDevice, String screen);

    private static native String nativeExternalHttpDetail(String job, String type, String remote);

    private static native int nativeExternalMediaKey(int code);

    private static native String nativeStartupParse(String text);

    private static native String nativeStartupStarted(String state, boolean onPurpose);

    private static native String nativeStartupLoading(String state, boolean automatic);

    private static native String nativeStartupDisarm(String state);

    private static native String nativeStartupStable();

    private static native int nativeStartupPaused(String state);

    private static native int nativeStartupRetryFailed(String state);

    private static native int nativeStartupOnPurpose(int reason, long exitAt, long armedAt);

    private static native String nativeLineBudgetTake(int lines, long windowMs, long windowStart, int used, long now);

    private static native int nativeMemoryTrimRelevant(int level);

    private static native String nativeMemoryShouldLog(String lastLevel, long lastLogged, String level, long now);

    private static native String nativeMemoryDetail(String level, long availMb, long thresholdMb, boolean low,
                                                    long javaMb, long nativeMb);

    private static native String nativePlaybackVia(String url);

    private static native long nativePlaybackAccountDelta(long now, long mark);

    private static native int nativePlaybackCountKind(int state, boolean playRequested, long ready, boolean seeking);

    private static native long nativePlaybackReadyAt(int next, long ready, long started, long mark);

    private static native int nativePlaybackStartsBuffer(int next, int state, long ready, boolean playRequested, boolean seeking);

    private static native int nativePlaybackSeekingAfterSeek(int state);

    private static native int nativeResourceFailureStatus(boolean transientType, String messages);

    private static native int nativeResourceIsCancellation(boolean cancelType, String messages);

    private static native int nativeResourceDetailStatus(boolean resultNull, boolean hasMsg, String message,
                                                         boolean listEmpty, boolean hasPlayable);

    private static native int nativeResourcePlaybackStatus(int errorStatus, boolean resultNull, boolean hasMsg,
                                                           String message, boolean urlEmpty);

    private static native int nativeResourceIsSearchCard(boolean hasId, boolean hasName, boolean folder, boolean action);

    private static native int nativeDevicePayloadFit(int stage, int encodedLength);

    private static native String nativeDeviceFormatMb(long bytes);

    private static native int nativeDeviceDecoderRoom(int count);

    private static native String nativeAuthDigestChallenge(String challenge);

    private static native String nativeAuthDigestInput(String ha1, String ha2, String nonce, String nc, String cnonce,
                                                       String qop);

    private static native String nativeAuthDigestHeader(String username, String realm, String nonce, String uri,
                                                        String nc, String cnonce, String qop, String response,
                                                        String opaque);

    private static native String nativeConfigDecodeFix(String url, String data);

    private static native String nativeConfigDecodeExtract(String data);

    private static native String nativeConfigDecodePad(String key);

    private static native String nativeSelfTest();
}
