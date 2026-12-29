# Rust core for yingshi

This is the Rust half of the app. It is not a second UI: Android still renders with media3 because
the hardware HDR/Dolby Vision/AVS/VVC pipeline is the part that must not regress. The Rust crates
own the data and decision layer, and the Java side is a thin adapter.

Current core build: `ysc-core 0.44.0`.

## Crates

- `core` (`ysc-core`): source configuration, site classification, track facts, HDR detection,
  RFC 3986 URL resolution, proxy host rules, DNS overrides, response-header rule selection and
  the playback quality/line/retry decisions, plugin routing/JAR ABI facts and the sanitized
  JavaScript failure description, plus play-line splitting and episode numbering/selection.
  Search-title relevance (NFKC, season/installment, quality and year decorations) is there too.
  Release-manifest validation and ABI package selection are there as well. Pure Rust, no Android
  dependency, covered by `cargo test`.
- `android` (`ysc-android`): JNI exports built as `libysc_core.so`.

## Current integration

- `com.github.catvod.rust.RustCore` loads the library; every call has a Java fallback and never
  throws into playback.
- `HdrDetector` asks Rust first and falls back to the Java implementation when the library is
  missing or returns an error.
- `UrlUtil.resolve` asks Rust first and falls back to `UriUtil`; `OkProxySelector` asks Rust for
  the matching rule and keeps the Java matcher as a fallback for an unavailable library or a
  malformed rule payload.
- `OkDns` asks Rust for the host override and caches the result per hostname; `ResponseInterceptor`
  asks Rust for the matching header-rule indices. Both keep the original Java path as fallback.
- `Proxy.getUserInfo` asks Rust to pick the proxy endpoint credential; `ProxyRedirectInterceptor`
  asks Rust whether to follow, convert to GET and drop `Authorization`. OkHttp still performs the
  request and resolves the final URL.
- `VodQualityPreference` asks Rust to rank declared quality labels; `VodFallbackPolicy` asks Rust
  which line to try next, and `VodRetryBudget` asks Rust whether the failing request still has an
  in-place retry left. `VodSkipPolicy` asks Rust to normalize opening/ending skips and the resume
  position. The Java implementations stay as fallback for an unavailable library, and the
  controller still owns search, screen switching and the media3 request itself.
- `History` asks Rust for merge eligibility, line-scoped skip carry-over, saveability and the
  five-second progress-save throttle; `VodDetailCache` asks Rust for TTL/identity validation and
  the prune count. Room tables, SQL migrations and cache file I/O remain on Android.
- `BaseLoader` asks Rust which loader an API belongs to (Python, JavaScript, `csp_` JAR), and
  `SiteApi.apiLabel` asks Rust for the diagnostic label. `JarLoader` asks Rust to split
  `address;md5;checksum`, validate a 32-digit checksum, derive the spider class name, shorten the
  crash-trail package key and classify the package source, and to recognize an ABI mismatch.
  `JsFailure.describe` asks Rust for the same type/`missing=`/`notFunction=` summary, so a
  JavaScript message never reaches the log. `DexClassLoader`, QuickJS, Chaquopy, plugin proxies
  and the `MissingClasses`/`LethalSuspects` persistence state machine remain on Android.
- `Vod.setFlags` asks Rust to pair `vod_play_from` / `vod_play_url` into lines, and
  `Flag.setEpisodes` asks Rust for the `#`/`$` episode split with the `%02d` fallback name.
  `Flag.same`/`closest` ask Rust for the best episode index, including the season preference and
  the closest-number fallback. `Flag.refreshEpisodes` asks Rust for a kept/fresh step plan (same
  names meet in source order even when reversed, a dropped playing episode is reinserted at its old
  place); Java applies it so the episode in hand stays the same object. `Episode`/`Flag` objects
  and traditional-Chinese translation stay on Android.
- `VodBrowse` asks Rust to order an aggregate search, and the TV search page asks Rust for one
  title's score at a time: an exact title, then a title containing the
  query, then the rest, with season aliases (`第二季`/`S02`/`Season 2`), sequels, picture quality
  and isolated years normalized before comparison; a card whose detail/playback recently failed
  ranks after a healthy card with the same title; equal cards keep source-arrival order; exact
  duplicate cards are dropped; the limit is applied last. `Trans.t2s` (traditional to simplified)
  runs before the call, the source futures and `ResourceHealth`'s state stay on Android, and the
  Java comparator is the fallback for both the aggregate list and the per-title score.
- `GitHubRelease.select` asks Rust to validate the published update manifest and pick the package
  for the device ABI order: manifest size/SHA-256, application id, flavor, schema, version name,
  minimum SDK, asset name/size/SHA-256 and duplicate ABIs are checked in Rust. Network requests,
  GitHub JSON parsing, download progress and installation stay in Java; the original Java
  validation remains as the fallback when the library is unavailable.
- `UpdateNotice.newer`/`mandatory` ask Rust for the numeric `x.y.z` comparison and the mandatory
  minimum rule; `ReleaseNotes` asks Rust for the hidden `ysc-min-version`/`ysc-important` markers,
  the plain-text rendering and the tagged bullet rows. Dialog widgets, preferences and the update
  window stay on Android, and the Java parsers remain as the fallback.
- `UpdateMirror` asks Rust to normalize the mirror directory, map a published GitHub asset to its
  mirror copy and decide whether a URL still belongs to the mirror's host/port/path. The OkHttp
  `HttpUrl` parse stays in Java because it validates the URL object the request layer uses.
  `UpdateStorage` asks Rust for the download threshold (package twice plus the reserve), while the
  filesystem's usable-space read stays on Android.
- `UpdateHttp` asks Rust whether a URL is one of GitHub's official update hosts, which statuses are
  redirects and what a GitHub API failure means. OkHttp still owns DNS, TLS, redirect resolution
  and the response body. The update-cache filter (verified-package name pattern) and the one-day
  expiry rule are in Rust too; listing and deleting cache files stay on Android.
- `MaintenanceHttp` asks Rust whether an update/log endpoint is acceptable (HTTPS, no credentials,
  debug-only loopback), whether a response may be read as text (2xx with a body) and whether the
  next chunk would cross the byte cap. Reading the response stream and the UTF-8 decoding stay in
  Java because they own the OkHttp body.
- `CacheJanitor` asks Rust to read the version code from `ysc-update-*.apk`, decide whether an
  installed update is old enough to delete, derive a plugin file's group stem and apply the
  one-day/30-day plugin windows and the EPG cutoff. Directory traversal, grouping and deletion
  stay on Android because they own the filesystem.
- `LogUploader` asks Rust for the `X-Device-Info`/`X-Device-Id` shape limits, the user-facing
  rejected-batch message, the short `error` reason extracted from a server body and the upload
  receipt equality check (persisted flag, batch id, byte count, SHA-256 and report id). gzip,
  OkHttp request execution and the RingLog file buffer stay in Java because they own the network
  and the on-disk log.
- `Updater` asks Rust whether a mirror transfer is too slow (`20 s` floor, `128 KiB/s` minimum)
  and for the displayed KiB/s value. The stopwatch and the download loop stay in Java because
  they own the live connection and progress UI.
- `LogSanitizer` asks Rust to bound a diagnostic line to 8192 characters, replace authorization/
  cookie headers, whole URLs (signed paths included) and token/password/secret values, then flatten
  line breaks. The RingLog file write and the diagnostic event construction stay in Java because
  they own the on-disk log and the event payload.
- `DiagnosticLog.crashSummary` asks Rust to format a Java exception summary: three causes at most,
  twelve frames for the throwable itself, four for each cause and a `...N more` tail. Java walks
  the `Throwable` graph and builds a bounded JSON payload because type/message/frame text only
  exists on the Android side; the uncaught handler and the RingLog write stay there too.
- `NativeCrashSummary` asks Rust to parse the AOSP debuggerd tombstone: signal/code, the crashing
  thread's first eight frames and a whitespace-flattened abort cut at 300 characters. Java still
  reads the bounded 2 MiB `InputStream` because the stream belongs to `ApplicationExitInfo`;
  malformed bytes return to the Java parser as fallback.
- `ExternalControl` asks Rust which external-control events may become a log line: package-name
  shape, key display name and media-key table, the ordinary-remote versus injected-key rule, the
  HTTP `control`/`search`/`push` allow-list, LAN/local origin and the short control-type check.
  Reading `KeyEvent`, `View` accessibility callbacks and the LAN request stays in Java because
  they own the Android objects.
- `StartupGuard.State` asks Rust for the entire persisted state machine: parse/clamp/encode, the
  armed death count, pause and retry-failed flags, the one-try user load, disarm and stable reset,
  plus the `ApplicationExitInfo` on-purpose reason/time window. Java still reads and writes the
  small state file, runs the 15-second timer and queries `ActivityManager` because those own the
  Android lifecycle and storage.
- `LineBudget` asks Rust for the per-window line allowance: window reset, clock-set-back handling,
  the used counter and the allowed decision. Java only keeps the two counters and the synchronized
  entry point because it is called from every diagnostic event.
- `MemorySignal` asks Rust whether a trim level means memory pressure (`TRIM_MEMORY_UI_HIDDEN` is
  not), whether the same level may be logged again (30 s), and for the `memory_trim` detail line.
  Reading `ActivityManager.MemoryInfo`, the Java/native heap numbers and `CrashTrail` stay in Java
  because they own the platform counters and the crash trail.
- `CrashTrail` asks Rust for the budgets of its ring: the newest-eight call window, the call-name
  sanitizer/cap (40), the package-key sanitizer/cap (12) and the non-negative saturating age. The
  memory-mapped file, the live state map, the screen/memory fields and the trail parser stay in
  Java because they outlive the process and own the file.
- `PlaybackHealth` asks Rust for the media-source label (`local<port>`, `lan`, `remote`, `other`,
  never a host or path) and the timing decisions: non-negative account delta, played/buffered
  classification, first-READY stamp, buffer-transition rule and buffered-seek waiting. The clock,
  log sink, session object and static active/summary state stay in Java because they own playback
  lifecycle and diagnostics.
- `ResourceHealth` asks Rust for the failure classification (transient vs invalid), the
  cancellation check, the detail/playback status verdicts and the search-card shape test. The
  `Throwable` walk, status enum and per-card health table stay in Java because they own the
  platform exceptions and the in-memory cache.
- `SourceBench`/`SourceWarmup` ask Rust for the failed-round count (capped at three), the rest
  window guard (a clock set back cannot park a source), the warmup skip order (left Home, not
  ready, already warmed), the 3 GiB search-plugin gate and the 30-day recent-history cutoff. The
  maps, preferences, timer, `Site` objects and `ActivityManager` memory info stay in Java because
  they own the platform state.
- `SearchPaging` asks Rust when a further page may start (selection, in-flight, exhausted, failed
  vs retry), whether the empty-scan cap stops it, whether a scroll is needed unless forced, and
  the two-retry budget with its growing 700/1400 ms delay. The cursor maps, callbacks,
  `RejectedExecutionException` handling and main-thread posting stay in Java.
- `SourceIdentity` asks Rust for the canonical field string and its SHA-256 digest: the header map
  is rendered like a Java `TreeMap.toString()` and sorted by UTF-16 code units, so the `v2:` id
  matches the Java fallback for every key. Building the payload from the `Site` object stays in
  Java because the bean owns the configuration fields.
- `WeatherLocation` asks Rust for coordinate validation, the CN/HK/MO/TW language split,
  administrative-suffix stripping, the 10 km haversine area check, the ipip.net mainland place
  parse and the Open-Meteo candidate scoring (city name/admin2 match, capital flag, population
  tie-break, by-city strictness). Gson decoding, the `Site`/weather request and the Han-script
  check stay in Java because they own the platform and network data.
- `SourceInput`/`SourceNames` ask Rust for the config-URL shape (length, whitespace/control,
  http(s), credentials/fragment/port), the 60-unit line-name budget, the aggregate metadata-name
  rule and the file-stem-vs-generic/hex-id fallback. `java.net.URI`, IDN conversion and Gson
  stay in Java because they produce the URL/objects the request layer uses.
- `DriveLogins` asks Rust for the drive-family naming (夸克/UC/百度/阿里/115/123/迅雷/天翼/移动),
  the explicit expired/missing-login wording, the readable source sentence, the login-needed
  tuple and its grouped text, the status row text, the three-failing-play count and the
  saved-line-vs-first decision. The `Throwable` walk, preferences, `Flag` sorting and the
  plugin's encrypted login storage stay in Java.
- `WeatherInfo` asks Rust for the WMO weather family/description, the WWO-to-WMO mapping, the
  low-precision solar daylight check and the wttr.in backup reading (believable temperature
  only). The weather request, Gson object and animation widgets stay in Java because they own
  the network and UI.
- `SearchSourceGate`/`SourceManager` ask Rust whether the aggregate search waits for the config,
  whether a site's searchable flag is 1, whether a name is automatic/usable and whether a
  metadata download passed 2 MiB. `Site` objects, the database, OkHttp and EventBus stay in Java.
- `CloudLoginChooser`/`LoginWait` ask Rust which drive option wins (夸克/嘟嘟 label), whether a
  repeat pick is still inside its window, and the login-dialog wait state machine (open/close,
  paused milliseconds). Dialog views, `SystemClock` and plugin storage stay in Java.
- `DiscoveryScanBudget`/`SourcePageCursor`/`FollowEpisodes` ask Rust for the three-empty-round
  pause, the raw-page next/exhausted step (rejected rows still advance, repeated or overlong
  pages stop), and the episode identity (number, season/episode, URL, unknown slot). The seen-id
  set, `Flag` lists and follow scheduler stay in Java because they own the live collections.
- `TitleInitials` asks Rust for the polyphone-initial table, the per-character slots, the title
  prefix and the consecutive-slot match. The transliterator callback that supplies each main
  reading stays in Java because it owns the pinyin engine.
- `HotRank` asks Rust to reduce Douban's collection and 360kan's rank to the same hot-word
  payload: direction marks stripped, blanks dropped, order-preserving dedup and a ten-title cap.
  OkHttp, the category request and the search page stay in Java.
- `FollowList`/`FollowChecker` ask Rust for the due window (6 h, 3 d for a single episode, clock
  moved back), the monotonic count/update rule, delivery matching, the notice sentence and the
  title/history filters. The entry map and its saved JSON stay in Java.
- `SourceDiscoveryOrder` asks Rust for the whole card plan: language-mark base titles, standalone
  years, per-source newest-first, round-robin merge, 首映时间/高分优先 sorting and version dedup.
  The `Vod` beans and the incremental `Groups` map stay in Java.
- `SourceDiscoveryRoundStats` asks Rust to unwrap an `ExecutionException` family chain and to build
  the aggregate summary JSON. The live counters and the `Throwable` walk stay in Java.
- `ShortDramaTitles` asks Rust to normalize the typed query, rank initials before full pinyin,
  return the prefix/whole-title search term and test initials/pinyin/English word initials. The
  transliterator and the title index stay in Java.
- `DiscoveryContentGate` asks Rust for the restricted-label regex, audience-word exclusions, the
  age-facet rules, the movie/TV/variety families and the recursive explicit-metadata walk. Gson
  objects and the catalog request stay in Java.
- `SourceDiscoveryPlanner` asks Rust for the filter term comparisons: genre aliases, region
  aliases/broad scopes, year ranges, sort equivalents and the regional category scope. The
  `plan()`/`accepts()` orchestration and the `State` map stay in Java.
- `DeviceReport` asks Rust for the upload-header budget (keep, drop the decoder list or give up),
  the one-decimal megabyte text and the per-type decoder cap. `MediaCodecList` queries, the
  display/memory/storage fields and the Base64/Gson encoding stay in Java because they own the
  platform APIs. The payload also includes `RustCore.selfTest()`, so a support log proves which
  core build is running.

## Build

```powershell
cd rust
cargo test -p ysc-core
powershell -ExecutionPolicy Bypass -File .\build-android.ps1
```

`build-android.ps1` writes `arm64-v8a` and `x86_64` libraries into
`app/src/main/jniLibs`. Then build the app normally:

```powershell
$env:JAVA_HOME='D:\Tools\jdk-21'
.\gradlew.bat :app:assembleMobileDebug :app:assembleLeanbackDebug -PtestAbi=arm64-v8a
```

## Migration order

1. Source configuration and site registry (done).
2. URL resolution, proxy, DNS, response-header, redirect and proxy-auth policy (done).
3. Playback line choice, retry budget, quality selection and skip windows (done); source-search
   orchestration stays in Java because it drives UI and plugin calls.
4. History merge/skip and detail-cache retention rules (done); Room schema and migrations stay
   native because they are storage, not playback policy.
5. Spider host and plugin ABI (done): plugin kind routing, JAR address/checksum, spider class
   name, ABI mismatch detection and JS failure sanitizing are in Rust. `DexClassLoader`, QuickJS,
   Chaquopy, proxy/parse calls and the missing-class/lethal-suspect persistence state machine stay
   in Java because they own runtime objects and stored state, not pure decisions.
6. Detail field normalization (done): play-line pairing, per-line episode splitting, episode
   selection and the refresh-merge plan are in Rust. Object construction, translation and applying
   the plan stay in Java because they touch Android types and must keep object identity across a
   refresh.
7. Aggregate search ordering (done): title relevance (NFKC, season/installment, quality and year
   decorations), health tie-break, duplicate removal and the result limit are in Rust. The same
   title scorer serves both `VodBrowse`'s list ordering and the TV search page's letter/candidate
   ranking through `RustCore.rankScore`. Source scheduling, cancellation, the
   traditional-to-simplified table and the local health observations stay in Java because they own
   threads, Android resources and in-memory state.
8. Release update-manifest selection (done): manifest integrity, application/flavor/schema/SDK
   checks and ABI package selection are in Rust. GitHub HTTP, JSON parsing, download and
   installation stay in Java because they own the network, UI and package manager.
9. Release version and notes policy (done): numeric version comparison, the mandatory minimum rule
   and update-notes Markdown parsing (hidden markers, plain text, tagged rows) are in Rust.
   Preferences, dialog widgets and the downloaded-package signature check stay on Android because
   they own storage, UI and `PackageManager`.
10. Mirror whitelist and cache-space policy (done): HTTPS directory normalization, asset mapping,
    host/port/path ownership and the free-space threshold are in Rust. `HttpUrl` validation and
    the filesystem's usable-space read stay on Android because they own the request object and
    the storage call.
11. Update transport and cache-expiry policy (done): the GitHub host whitelist, redirect statuses
    and API status messages, plus the cached-package name filter and one-day expiry, are in Rust.
    OkHttp request execution, redirect resolution and file listing/deletion stay on Android because
    they own the live connection and the filesystem.
12. Maintenance endpoint and text-response policy (done): endpoint validation and the status/body
    gate are in Rust. Reading the stream, enforcing the byte cap and decoding UTF-8 stay on Android
    because they own the live response body.
13. Cache-retention policy (done): update-package version parsing, plugin stems, plugin/staging
    keep windows and the EPG cutoff are in Rust. The directory walk, grouping and file deletion
    stay on Android because they own the filesystem.
14. Log-upload and mirror-speed policy (done): header shape limits, rejected-batch text, reason
    extraction and receipt validation, plus the slow-mirror threshold and KiB/s value, are in Rust.
    gzip/OkHttp transfer, the RingLog buffer and the download loop stay in Java because they own
    the live connection and the on-disk log.
15. Diagnostic-log sanitizing (done): input bounding, credential headers, URLs, secret keys and
    line-break flattening are in Rust. RingLog persistence and event construction stay in Java
    because they own the on-disk log and the diagnostics payload.
16. Java crash summaries (done): the cause depth, per-cause frame budget and `...N more` tail are
    in Rust. Walking `Throwable.getCause()`/`getStackTrace()` and persisting the uncaught event
    stay in Java because `Throwable` and the emergency log writer only exist there.
17. Native tombstone summaries (done): protobuf framing, signal/code, crashing-thread frame
    selection, function truncation and the abort text are in Rust. Reading the 2 MiB
    `ApplicationExitInfo` stream and the emergency log write stay in Java because they own the
    platform stream and the RingLog.
18. External-control allow-lists (done): package/key naming, the media-key table, the
    key-detail/log decision and the HTTP control/search/push rules are in Rust. `KeyEvent`,
    accessibility callbacks and the LAN server stay in Java because they own the live Android
    objects and requests.
19. Start-up guard state machine (done): the state encoding, death counting, pause/retry rules,
    user-requested one-try load, disarm/stable reset and on-purpose exit window are in Rust.
    The state file, 15-second timer and `ActivityManager` query stay in Java because they own
    the Android lifecycle and storage.
20. Log line budget (done): window rollover, clock-set-back handling and the allowed/used decision
    are in Rust. The synchronized counter holder stays in Java because every diagnostic event
    calls it.
21. Memory-pressure signals (done): the trim-level filter, the 30-second same-level repeat rule and
    the measurement line are in Rust. `ActivityManager.MemoryInfo`, heap counters and the crash
    trail stay in Java because they own the platform data.
22. Playback health rules (done): the source label and the timing primitives (delta, played/
    buffered classification, readiness stamp, buffer start, buffered seek) are in Rust. The live
    clock, session fields, log sink and static summary stay in Java because they own playback
    lifecycle and diagnostics.
23. Resource health rules (done): the failure classification (transient vs invalid), the
    cancellation check, the detail/playback status verdicts and the search-card shape test are in
    Rust. The `Throwable` walk, status enum and per-card health table stay in Java because they
    own the platform exceptions and the in-memory cache.
24. Device report budget (done): the encoded-size budget (keep/drop decoders/give up), the
    one-decimal megabyte text and the per-type decoder cap are in Rust. `MediaCodecList`, the
    display/memory/storage fields and the Base64/Gson encoding stay in Java because they own the
    platform APIs.
25. Maintenance read budget (done): the per-chunk cap check (saturating, so a hostile size cannot
    wrap) is in Rust. Reading the response stream and decoding UTF-8 stay in Java because they own
    the OkHttp body.
26. Crash-trail budgets (done): the newest-eight window, the call-name/package-key sanitizers and
    caps, and the non-negative saturating age are in Rust. The memory-mapped file, the live state
    map and the trail parser stay in Java because they outlive the process and own the file.
27. Source rest/warmup decisions (done): the failed-round cap, rest-window guard, warmup skip
    order, search-plugin memory gate and recent-history cutoff are in Rust. The preference maps,
    timer, `Site` objects and `ActivityManager` memory info stay in Java because they own the
    platform state.
28. Aggregate-search paging decisions (done): the page gate, empty-scan cap, scroll gate and the
    retry budget/delay are in Rust. The cursor maps, callbacks and main-thread posting stay in
    Java because they own the live search screen.
29. Source identity digest (done): the canonical field string, the Java-style header rendering,
    the UTF-16 key order and the `v2:` SHA-256 digest are in Rust. Building the payload from the
    `Site` bean stays in Java because it owns the configuration fields.
30. Weather location rules (done): coordinate validation, the country/language split, suffix
    stripping, the 10 km area check, the ipip.net place parse and the geocoding candidate score
    are in Rust. Gson decoding, the weather request and the Han-script check stay in Java
    because they own the platform and network data.
31. Source input rules (done): the config-URL shape, line-name budget, metadata-name rule and
    file-stem fallback are in Rust. `java.net.URI`, IDN conversion and Gson stay in Java because
    they produce the URL and site objects the request layer uses.
32. Cloud-drive line rules (done): family naming, expired/missing wording, readable text,
    login-needed/login text, status text, failing-play count and the saved-line decision are in
    Rust. The `Throwable` walk, preferences, sorting and encrypted login storage stay in Java.
33. Weather condition mapping (done): WMO families/descriptions, WWO codes, the solar daylight
    check and the wttr.in temperature/code reading are in Rust. The weather request, Gson object
    and animation widgets stay in Java because they own the network and UI.
34. Search/config gate rules (done): the wait decision, searchable flag, automatic/usable names
    and the 2 MiB metadata budget are in Rust. `Site` objects, the database, OkHttp and EventBus
    stay in Java because they own the platform state.
35. Cloud-login choice and wait (done): the chooser index, the repeat-pick window and the
    login-dialog wait state machine are in Rust. Dialog views, `SystemClock` and plugin storage
    stay in Java because they own the UI and clock.
36. Discovery pacing and follow identities (done): the three-empty-round pause, the raw-page
    cursor step and the episode identity rules are in Rust. The seen-id set, `Flag` lists and
    the follow scheduler stay in Java because they own the live collections.
37. Short-drama title initials (done): the polyphone table, slot layout, prefix and
    consecutive-slot match are in Rust. The transliterator callback stays in Java because it
    owns the pinyin engine.
38. Hot-word reduction (done): Douban/360kan title cleaning, order-preserving dedup, the ten-title
    cap and the `{"data":[...]}` payload are in Rust. OkHttp and the search page stay in Java.
39. Follow-up update decisions (done): due windows, monotonic episode counts, delivery matching,
    the notice sentence and title/history filters are in Rust. The entry map and saved JSON stay
    in Java because they own the persisted state.
40. Source-discovery card order (done): base titles, year parsing, per-source newest-first,
    round-robin merge, whole-list sorting and version dedup return a `(slot,item)` plan from
    Rust. The `Vod` beans and the incremental admission map stay in Java.
41. Discovery round statistics (done): the error-family chain resolution and the aggregate summary
    JSON are in Rust; only fixed families are accepted. The live counters and `Throwable` walk
    stay in Java because they own the exceptions.
42. Short-drama typed search (done): query normalization, initials/pinyin ranking, the
    prefix/whole-title search term and the contains rule are in Rust. The transliterator and the
    title index stay in Java because they own the pinyin engine and live catalog.
43. Discovery content gate (done): restricted labels, audience-word exclusions, numeric age
    facets, movie/TV/variety families and the recursive explicit-metadata walk are in Rust.
    Gson objects and the catalog request stay in Java.
44. Discovery filter terms (done): genre aliases, region aliases/broad scopes, year ranges,
    sort equivalents and the regional category scope are in Rust.
45. Source-discovery planning (done): category-kind scoping, declared facet defaults, adult and
    numeric-age selection, year expansion, query order, mapped-constraint tracking and the
    item-admission checks are in Rust. The saved `State` map, Gson serialization and `Vod` beans
    stay in Java because they own the preferences, transfer objects and source cards.
46. Douban discovery requests (done): web/mobile fallback URLs, provider tags, pagination,
    URL-encoder quirks, refusal codes and the ten-minute web window are in Rust. OkHttp, headers
    and the request objects stay in Java because they own the network and Android state.
47. AiDrama saved-state gates and pagination (done): partial-catalog restoration checks,
    order-insensitive query equality, default/native cold-start eligibility and the
    three-unproductive-page cursor are in Rust. Catalog objects, saved JSON and the visible card
    map stay in Java because they own the UI state and source beans.
48. AiDrama selection state (done): defaults, declared-choice selection with label-compatible
    type switching, scoped restore, canonical serialization and the type-only reduction are in
    Rust. Catalog beans, the preference string and the visible groups stay in Java because they
    own the UI model.
49. AiDrama catalog normalization (done): label trimming, first-wins option/group/category dedup,
    the `__category` exclusion and the empty-label/empty-option filters are in Rust. Result
    beans, adult filtering and the visible catalog stay in Java because they own the source data.
50. AiDrama metadata cache policy (done): revision resets, the thirty-minute TTL, access-ordered
    LRU, the 32-entry bound and refused refreshes are in Rust. Cached catalogs and the preference
    objects stay in Java because they own the beans.
51. Source-discovery session policy (done): the two-attempt retry budget, the 5–20 second source
    deadline and the revision-scoped metadata cache are in Rust. Worker pools, source slots and
    cached categories stay in Java because they own the threads and beans.
52. Source-discovery catalog mapping (done): folder/empty-id removal, type/filter/choice field
    trimming and the adult flags are in Rust. Result beans and the visible category list stay in
    Java because they own the source data.
53. AiDrama source identity and error family (done): the SHA-256 source signature, the 5–20 second
    work budget and the cause-chain no-results check are in Rust. Site beans and `Throwable`
    objects stay in Java because they own the live source and exception state.
54. Douban discovery filter state (done): per-tab defaults, declared-choice selection, the tab-5
    type/form exclusivity rules, content-free serialization and validated restore are in Rust.
    The visible groups and `Vod` beans stay in Java because they own the UI model.
55. Douban response normalization (done): item-list discovery, wrapper unwrapping, subject
    discriminators, adult-metadata gating, cover/rating/year cleanup, raw paging evidence and
    `hasMore` are in Rust. `Vod` beans and Java string hashes stay in Java because they own the
    platform objects.
56. Search relevance primitives (done): the containment rank, bounded longest common substring,
    ASCII/Chinese season parsing and the acceptance rule are in Rust. NFKC and traditional-to-
    simplified normalization stay in Java because they own the conversion table.
57. Search title decorations (done): NFKC quality-token removal, isolated `18xx`–`21xx` year
    detection, bracket/suffix decoration rules and first-year reporting are in Rust. The
    traditional-to-simplified conversion and the final title normalization stay in Java because
    they own the conversion table; Rust receives the normalized source for the year comparison.
58. Aggregate-search round reporting (done): the progress line and the closed-round diagnostic
    line, including the six-busiest error families (count descending, name ascending), are in
    Rust. The worker pool, `Site` identity and exception classes stay in Java because they own
    the live search state.
59. Poster labels (done): declared totals, update progress, episode names from remarks and
    cloud-drive file names (SxxExx / EPxx), watched-position formatting, ratings, source
    identity and the combined card label are in Rust. The cards and their views stay in Java
    because they own the UI bindings.
60. Episode season and match score (done): `S02E05` / `第二季` / `第3季` season detection and
    the exact/name/number/substring match score are in Rust, using Java's UTF-16 length rule.
    The episode bean, `Trans` conversion and list selection stay in Java because they own the
    objects and the conversion table.
61. Episode number parsing (done): `Util.getNumber` now calls the Rust parser that drops
    bracketed text, years and quality tokens before reading `EP`/`第`/`E`/separator numbers or
    the remaining digits. The episode objects stay in Java because they own the list state.
62. Live playlist text primitives (done): M3U detection, rightmost `key="value"` attributes,
    the channel name after the last usable comma and the space-separated keyword fallback are
    in Rust. Groups, channels, catch-up beans and the setting state machine stay in Java
    because they own the live objects.
63. Decoder frame diagnostics (done): the 60 fps capability check, first-limit classification
    and the baseline/reset/eligibility sample state machine are in Rust. The media3 renderer
    and its counters stay in Java because they own the live playback objects.
64. Provider response schema (done): the fixed success-message set, the `error` field judgement
    and player-URL shape validation/cleanup (quality pairs and `{values:[{v}]}` objects) are in
    Rust. HTTP, JSON parsing and the `JsonObject` mutation stay in Java because they own the
    response objects.
65. Search failure messages (done): explicit stop/cancel, the runner's own `Timed out` deadline,
    retryable transport-timeout wording and deterministic TLS certificate/hostname/trust/pin
    tokens are classified in Rust. Exception identity and the bounded retry scheduler stay in
    Java because they own the live failures and tasks.
66. Vod remark label (done): the bare-zero score filter (`0`, `00`, `0.0`, `0分`, with optional
    whitespace) and trimming are in Rust. The card binding and visibility stay in Java because
    they own the views.
67. Notice filter (done): the exact `请求异常` notice, including the optional punctuation tail of
    at most 40 UTF-16 units and the whitespace/ideographic-space bounds, is matched in Rust. The
    caller and the display roads stay in Java because they own the UI events.
68. Extractor match rules (done): YouTube hosts, Thunder/magnet/ed2k/torrent links and the Force
    `p2p`–`p9p`/`mitv` schemes are recognised in Rust. NewPipe, the Thunder SDK and the Force
    service stay in Java because they own the playback integrations.
69. Live scalar settings (done): UA, referer/origin, parse/click, format (`mpd`/`dash`/`hls`
    mapping) and forceKey lines are parsed into a small update object in Rust. The key/DRM/header
    state stays in Java because it owns `ClearKey`, `Drm` and the JSON header maps.
70. Plugin silent notices (done): the Bilibili guest line, the `已过滤视频中广告(…条)` line, the
    `弹幕【…】加载成功(共…条)` line and the `请求异常` filter are matched in Rust. The plugin
    reflection/shape checks stay in Java because they own the live plugin classes.
71. Danmaku labels (done): the eight-digit date reader, the `第3集`/`第十三集`/`EP03`/`S01E12`/
    `3集` episode labels and the playing episode's number (with the general number fallback) are in
    Rust. The HTTP client and the danmaku objects stay in Java because they own the requests.
72. Danmaku result pick (done): the playing-episode match by number, the variety-show date match,
    the "no episode information" fallback and the single-result rule return an index from Rust.
    The danmaku objects and list stay in Java because they own the result entries.
73. Danmaku outcome line (done): the numbers-only `empty`/`found`/`unmatched` diagnostic text is
    formatted in Rust. The diagnostic logger stays in Java because it owns the log sink.
74. Danmaku result filtering (done): null/empty URL removal, first-URL deduplication and the
    128-result bound return kept indices from Rust. The danmaku objects stay in Java because they
    own the result entries.
75. Catch-up template tokens (done): `${…}`/`{…}` extraction and `(b…)`/`(e…)`/`utc:`/`utcend:`
    classification return token descriptors from Rust. Date formatting and URL appending stay in
    Java because they own the formatter and `URI`.
76. Live header maps (done): `#EXTHTTP:` and `header=` JSON objects become trimmed string maps in
    Rust, including the two-form merge and primitive/object value handling. Key/DRM state stays
    in Java because it owns `ClearKey` and `Drm`.
77. Live header parameters (done): the `#EXTVLCOPT:http-cookie` value and the
    `stream_headers`/`common_headers` `&`/`|`/`headers=` parameter split become header maps plus
    separate `drmScheme`/`drmLicense` values in Rust. `ClearKey` and `Drm` stay in Java because
    they own key material and license construction.
78. Image data URIs (done): the `data:` prefix, `image/*` MIME shape, `;base64` marker and
    payload span are validated and extracted in Rust. Base64 decoding and the image cache stay in
    Java because they own `android.util.Base64` and the cache.
79. Poster URL repairs (done): the observed `/空https://` prefix, protocol-relative `//` form and
    duplicated ffzy/liangzipic origin are repaired in Rust with Java's ASCII `trim()` bounds.
    Glide and the header builder stay in Java because they own the image request.
80. Danmaku response budget (done): the 2 MiB declared/streamed cap, output capacity and
    `charset` parameter parsing return a response plan from Rust. OkHttp's body stream,
    `Charset.forName` and the error/empty semantics stay in Java because they own the response.
81. Catch-up match fast path (done): a direct `url.contains(regex)` hit is decided in Rust so
    the common case avoids compiling a regex. Every miss returns to Java because Rust and Java
    regex dialects are not interchangeable.
82. Catch-up append (done): for conservative ASCII URI text with valid percent escapes, Rust
    decides whether a non-empty query exists and replaces every `?` in the suffix with `&`.
    Java keeps the regex replacement and `URI.create`, and handles every uncertain URI.
83. Image request headers (done): the `@Headers=`/`@Cookie=`/`@Referer=`/`@User-Agent=`
    suffixes, trimmed JSON header values and the Douban/liangzipic/ffzy referer hosts become the
    final URL plus header map in Rust. Glide's `GlideUrl`/`LazyHeaders` stay in Java.
84. Subtitle archive detection (done): the `.srt`/`.ass`/`.ssa`/`.vtt`/`.ttml`/`.xml`/`.dfxp`
    set, the `.zip` wrapper, URL query/fragment stripping and the name-before-URL preference
    return a plan from Rust. Cache paths and unzip stay in Java because they own the filesystem.
85. Search lane count (done): the 2.56 GiB threshold and the 4/16 lane choice move to Rust.
    `ActivityManager` memory reads stay in Java because they own the system service.
86. Catch-up date expansion (done): the common `yyyy`/`MM`/`dd`/`HH`/`hh`/`mm`/`ss`/`S`
    patterns, quoted literals, `timestamp` and UTC tokens are expanded in Rust using the
    offset Java supplies per instant. Text fields and unusual patterns return to Java's
    `DateTimeFormatter`.
87. HLS evidence (done): the HLS MIME set and the `.m3u8` path fallback for unspecified
    sources are decided in Rust; URLs that Java's `URI` parser would judge differently return
    to Java instead of guessing.
88. Media seek increment (done): the 500 ms hold threshold and the 10/30 second media-key
    choice move to Rust. Key events and the player call stay in Java.
89. Software-HEVC fallback guards (done): software decoder families, the 4K HEVC target
    check, the MPV/DRM/SMB gate and the ARM-primary runtime check move to Rust. The generic
    manual-selection identity policy stays in Java because it compares object identities.
90. Palette index (done): Java's UTF-16 `String.hashCode()` and the non-negative modulo move to
    Rust. The material palette arrays stay in Java because they are UI resources.
91. Playback load log gate (done): the 240-line budget, the 32 reserved error lines and the
    per-event interval (including a backwards clock) are decided in Rust. Event state and the
    counters stay in Java because they own the diagnostics instance.
92. Device log ID (done): SHA-256 and the Crockford base32 4-4 formatting move to Rust.
    ANDROID_ID reads, the random fallback and the preference stay in Java.
93. Trailing-character trim (done): `Util.substring` drops the last UTF-16 unit in Rust for
    BMP text. Text with surrogate pairs and negative counts return to Java, where a code-unit
    slice keeps its exact semantics.
94. Ring log record (done): the per-segment UTF-16 character budget, LF-to-space folding, lone
    surrogate replacement and the final newline move to Rust. File I/O and rotation stay in Java.
95. Ring log segment names (done): the 19-digit padded `events-<timestamp>-<uuid>.log` name and
    the strict `events-[0-9]+-[a-f0-9-]+\.log` check move to Rust. Directory access stays in Java.
96. Playback load lines (done): error-class sanitizing and the fixed load/bandwidth observation
    lines with their non-negative clamps move to Rust. Event tracking and counters stay in Java.
97. Refresh-rate label (done): the positive-finite check and the `%.2f` half-up formatting move
    to Rust. Reading the default display stays in Java.
98. Crash diagnostics state (done): the three-launch crash-upload cap and the trail/exit timing
    window for native plugin deaths move to Rust. File markers and exit records stay in Java.
99. Traffic sampling (done): the uninitialized-meter check, millisecond elapsed clamp and
    non-negative KiB/s rate move to Rust. TrafficStats reads, formatting and UI stay in Java.
100. Plugin crash guard classification (done): framework prefixes and reflection-proxy names are
     rejected in Rust before class-loader probing. The class lookup, cache and crash suppression
     stay in Java.
101. VOD preload start position (done): choosing the later of line opening and saved position,
     including Media3's `TIME_UNSET`, moves to Rust. History reads and playback calls stay in Java.
102. Search request budget (done): the source-search deadline clamp and remaining millisecond
     calculation move to Rust. Cancellation, HTTP call ownership and timeouts stay in Java.
103. Diagnostics media probe (done): throughput conversion and HTML/JSON sample rejection move
     to Rust. Network reads, HLS traversal, cancellation and size limits stay in Java.
104. Default video URL sniffer (done): wrapper-page blocking and the built-in media/RTMP pattern
     move to Rust for ASCII URLs. Configurable host rules and non-ASCII Java regex stay in Java.
105. Episode range layout (done): the 50-episode whole threshold, 30-episode base range, 12-range
     doubling cap and 6/4/2 column fit move to Rust. Episode objects and grid binding stay in Java.
106. Preload setting alignment (done): cache-size/time bounds and nearest-step rounding move to
     Rust. Preference storage, switches and byte/millisecond conversion stay in Java.
107. Playback speed stepping (done): the 0.1x..5.0x clamp, preset list, epsilon and wrap-to-min
     rule move to Rust. Slider setup, storage and localized formatting stay in Java.
108. Preferred text-language scoring (done): exact, Chinese primary/script and primary/subtag
     scoring move to Rust. Java Locale parsing and system-locale selection stay in Java.
109. Playback orientation decisions (done): screen, rotate, fullscreen and player orientation
     choices move to Rust as semantic codes. Android display state and ActivityInfo mapping stay in Java.
110. Subtitle layout normalization (done): legacy position scaling, -20..30 bounds, MPV axis
     mapping and secondary-track floor move to Rust. Preferences, sliders and rendering stay in Java.
111. External playback routing (done): result action classification and local file-share URI
     detection move to Rust. Android intents, bundles and player callbacks stay in Java.
112. Subtitle style bounds (done): source, scale, opacity, edge-width, shadow and secondary-position
     clamps move to Rust. Preference storage, colors and rendering stay in Java.
113. Preload setting completion (done): worker bounds, stored size/time bounds and quantized
     byte/millisecond conversions move to Rust. Preference storage and switches stay in Java.
114. Danmaku settings (done): text/transparency/stroke/projection bounds, timing and density
     bounds, plus the leanback minimums, line caps and bottom-comment suppression move to Rust
     with Java's NaN and signed-zero behavior. Preference storage, Android views and
     `DanmakuConfig.Builder` stay in Java because they own the settings and UI state.
115. Video-effect settings (done): the 0..13 preset range and custom saturation, contrast,
     brightness, sharpness, shadow, gamma, hue and temperature bounds move to Rust with Java's
     NaN and signed-zero behavior. Preset profile tables, preference storage and rendering stay
     in Java because they own the effect objects and GL pipeline.
116. Player and general setting bounds (done): engine, render, player size/scale, background,
     buffer, wall count/type, site mode and sync mode clamps move to Rust. Preference storage,
     tunnel side effects and Android UI choices stay in Java because they own the services and
     views.
117. Audio settings and channel modes (done): effect preset and advanced gain bounds, plus
     channel mode clamp, auto/balance availability, 2–8 channel checks, resolved mode and
     clip eligibility move to Rust. Preference storage, equalizer level arrays, band math and
     audio rendering stay in Java because they own the settings and audio pipeline.
118. Subtitle setting completion (done): the stored subtitle-position -20..30 clamp and the
     three supported edge types move to Rust. Legacy fractional-position scaling, preference
     storage, Android colors and CaptionStyleCompat/SubtitleView rendering stay in Java because
     they own the settings and views.
119. Audio preset curves (done): the twelve built-in equalizer gain curves, OFF/CUSTOM zero
     response, per-band clamping and millihertz-to-hertz integer truncation move to Rust in
     one native array call. Preference storage, band definitions, slider behavior and the audio
     engine stay in Java because they own the settings and rendering pipeline.
120. Video-effect preset profiles (done): all built-in basic/style profile tables, OFF/CUSTOM
     zero profiles and preset clamping are produced by Rust as one nine-field float array.
     `VideoEffectProfile` objects, custom preference fields and the GL color/detail effects stay
     in Java because they own the rendering state.
121. Video-effect math and no-op classification (done): warm/cool red and blue channel gains,
     color/tone/detail neutrality and the combined no-op decision move to Rust. Profile objects,
     custom preferences and the GL color matrix/shader programs stay in Java because they own
     the rendering state.
122. Video-effect color matrix (done): the 4x4 saturation/contrast/brightness/temperature matrix
     and its luma weights are computed in Rust and returned as one 16-element float array. Profile
     objects, shader programs, GL bindings and preferences stay in Java because they own rendering.
123. Equalizer band step snapping (done): range clamping, float step rounding and the second clamp
     move to Rust with invalid bounds left on Java's exception path. Band objects, centers, sliders
     and audio rendering stay in Java because they own playback state.
124. Plugin missing-class cache policy (done): the 30-day missing and 3-day lethal keep windows,
     1024/64 entry limits, freshness test and eviction count come from Rust. Ordered maps, saved
     text, package hashing and class lookups stay in Java because they own the cache state.
125. Verified plugin marker policy (done): the 24-hour reuse window moves to Rust together with
     the freshness decision, including clock rollback and long overflow. Marker files, SHA-256,
     identity checks and class loading stay in Java because they own files and plugin state.
126. Plugin DEX header detection (done): the eight-byte `dex\n` magic and trailing NUL check move
     to Rust. File reads, ZIP `classes.dex` inspection, hashing, downloads and loading stay in Java.
127. Source card-style selection (done): landscape/circle precedence, zero-ratio defaults and the
     resolved kind/ratio pair move to Rust. Style objects, Parcelable data, view types and layout
     stay in Java because they own the UI model.
128. TV browse navigation (done): cyclic focus-index wrapping with Java int overflow, negative-page
     clamping and half-open page ranges move to Rust. Focus state, MediaItem lists and slicing
     stay in Java because they own the Android TV browse tree.
129. Local source-refusal recognition (done): the loopback host spellings and HTTP error threshold
     move to Rust. Exception-chain walking, response reads, body truncation and text sanitizing
     stay in Java because they own Android/network objects and redaction policy.
130. Network diagnostics host labels (done): loopback, IP, known cloud-drive family and unknown-host
     classification move to Rust. Locale lowercasing, exception reasons, message redaction, timing
     counters and recording lifecycle stay in Java because they own OkHttp hooks and diagnostics.
131. Network diagnostics exception keywords (done): the fixed keyword priority table for EOS,
     timeout, cancellation, reset, refusal, abort, DNS, closed streams and TLS moves to Rust.
     Exception classes, locale lowercasing, unknown-message redaction and recording stay in Java.
132. Derived audio-effect configuration (done): effective balance, preamp compensation for the
     largest positive band and positive-band detection return together from Rust. Effect objects,
     preference storage, floating-point gain math and audio rendering stay in Java.
133. Local HTTP byte ranges (done): Range/If-Range precedence, closed/open/suffix parsing, clamping
     and invalid-range decisions move to Rust as one five-field result. NanoHTTPD headers and
     responses, file streams and non-ASCII header fallbacks stay in Java.
134. Local server safety guards (done): single-component upload/folder name validation and loopback
     remote-address recognition move to Rust. HTTP sessions, path canonicalization, symlink-aware
     deletion, file I/O and NanoHTTPD storage rules stay in Java.
135. Subtitle MIME selection (done): null/empty handling and extension classification for VTT,
     SSA/ASS, TTML/XML/DFXP and the SRT fallback move to Rust. Media3 MIME constants, subtitle
     objects and rendering stay in Java because Media3 owns those values and the player state.
136. MPV recovery policies (done): gpu-next frame-error recognition, the 100-failure/3-second
     window transition and one-shot trigger move to Rust together with FFmpeg's HLS probe-refusal
     recognition and the one-time HLS retry gate. MPV log delivery, detector/retry state and URI
     parsing remain in Java because they own playback objects and platform behavior.
137. HTTP Digest authentication rules (done): challenge parameter parsing with Java's ASCII
     `\w`, quoted/bare values, `String.trim` boundaries and duplicate last-wins semantics move
     to Rust together with qop `auth` selection, response-source assembly and Authorization
     header formatting. Basic/Base64 authentication, UUID nonces, MD5 hashing and OkHttp
     request/URI extraction stay in Java because they own Android primitives and requests.
138. Source configuration script-path repair (done): quoted `./x.js?y` and `../x.js?y` references
     are made absolute with the existing URL resolver, then remaining relative path text is folded
     and `__JS1__`/`__JS2__` placeholders are restored. Base64/AES decoding, JSON detection and
     HTTP requests stay in Java because they own Android crypto primitives and network calls.
139. Configuration decoder string helpers (done): the first `[A-Za-z0-9]{8}\*\*` payload marker
     extraction and the 16-character zero-filled AES key/iv block padding move to Rust with Java's
     `String.length` boundary. Base64 decoding and AES/CBC decryption stay in Java because they
     own Android primitives and crypto.

The UI and the media3 renderer stay on the Android side. Rewriting them in Rust would replace a
working hardware decode pipeline with a software one; that is a product regression, not a rewrite.
