package com.github.catvod.net.interceptor;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import com.github.catvod.bean.Header;
import com.github.catvod.rust.RustCore;
import com.github.catvod.utils.Json;
import com.github.catvod.utils.Util;
import com.google.common.net.HttpHeaders;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;

import java.io.IOException;
import java.io.InputStream;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.zip.Inflater;
import java.util.zip.InflaterInputStream;

import okhttp3.Interceptor;
import okhttp3.MediaType;
import okhttp3.Request;
import okhttp3.Response;
import okhttp3.ResponseBody;
import okio.BufferedSource;
import okio.Okio;

public class ResponseInterceptor implements Interceptor {

    private final List<Header> headers;
    private final ConcurrentHashMap<String, String> redirectMap;
    private final ConcurrentHashMap<String, int[]> matches;
    private volatile String rulesJson;

    public ResponseInterceptor() {
        headers = new CopyOnWriteArrayList<>();
        redirectMap = new ConcurrentHashMap<>();
        matches = new ConcurrentHashMap<>();
        rulesJson = "[]";
    }

    public synchronized void addAll(List<Header> items) {
        headers.addAll(items);
        rebuildRules();
    }

    public synchronized void clear() {
        headers.clear();
        redirectMap.clear();
        matches.clear();
        rulesJson = "[]";
    }

    @NonNull
    @Override
    public Response intercept(@NonNull Chain chain) throws IOException {
        Request request = check(chain.request());
        Response response = chain.proceed(request);
        String encoding = response.header(HttpHeaders.CONTENT_ENCODING);
        if ("deflate".equalsIgnoreCase(encoding)) return deflate(response);
        if (response.code() == 406 && redirectMap.containsKey(request.url().toString())) return redirect(request, response);
        if (response.code() == 302 && response.header(HttpHeaders.LOCATION) != null) redirectMap.put(response.header(HttpHeaders.LOCATION), request.url().toString());
        return response;
    }

    private Request check(Request request) {
        String host = request.url().host();
        Request.Builder builder = request.newBuilder();
        for (int index : find(host)) if (index < headers.size()) {
            Header item = headers.get(index);
            Json.toMap(item.getHeader()).forEach(builder::header);
        }
        return builder.build();
    }

    private int[] find(String host) {
        int[] cached = matches.get(host);
        if (cached != null) return cached;
        int[] result = RustCore.findHeaders(host, rulesJson);
        if (result == null) result = findJava(host);
        if (matches.size() > 512) matches.clear();
        matches.put(host, result);
        return result;
    }

    private int[] findJava(String host) {
        int[] result = new int[headers.size()];
        int count = 0;
        for (int index = 0; index < headers.size(); index++) {
            if (Util.containOrMatch(host, headers.get(index).getHost())) result[count++] = index;
        }
        return Arrays.copyOf(result, count);
    }

    private void rebuildRules() {
        JsonArray rules = new JsonArray();
        for (Header item : headers) {
            JsonObject rule = new JsonObject();
            rule.addProperty("host", item.getHost());
            rules.add(rule);
        }
        rulesJson = rules.toString();
        matches.clear();
    }

    private Response redirect(Request request, Response response) {
        return new Response.Builder().request(request).protocol(response.protocol()).code(302).message("Found").header(HttpHeaders.LOCATION, redirectMap.get(request.url().toString())).build();
    }

    private Response deflate(Response response) {
        InputStream is = new InflaterInputStream(response.body().byteStream(), new Inflater(true));
        return response.newBuilder().headers(response.headers()).body(getBody(response, is)).build();
    }

    private ResponseBody getBody(Response response, InputStream is) {
        return new ResponseBody() {
            @Nullable
            @Override
            public MediaType contentType() {
                return response.body().contentType();
            }

            @Override
            public long contentLength() {
                return -1;
            }

            @NonNull
            @Override
            public BufferedSource source() {
                return Okio.buffer(Okio.source(is));
            }
        };
    }
}
