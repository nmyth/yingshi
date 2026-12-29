package com.github.catvod.net;

import androidx.annotation.NonNull;

import com.github.catvod.bean.Doh;
import com.github.catvod.rust.RustCore;
import com.github.catvod.utils.Util;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;

import java.net.InetAddress;
import java.net.UnknownHostException;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.Supplier;
import java.util.stream.Collectors;

import okhttp3.Dns;
import okhttp3.HttpUrl;
import okhttp3.OkHttpClient;
import okhttp3.dnsoverhttps.DnsOverHttps;

public class OkDns implements Dns {

    private final ConcurrentHashMap<String, String> map;
    private final ConcurrentHashMap<String, String> resolved;
    private volatile Supplier<Doh> supplier;
    private volatile DnsOverHttps doh;
    private volatile String rulesJson;

    public OkDns() {
        this.map = new ConcurrentHashMap<>();
        this.resolved = new ConcurrentHashMap<>();
        this.rulesJson = "[]";
    }

    public synchronized void setDoh(Doh item) {
        HttpUrl url = HttpUrl.parse(item.getUrl());
        this.doh = url == null ? null : new DnsOverHttps.Builder().client(new OkHttpClient()).url(url).bootstrapDnsHosts(item.getHosts()).build();
        this.supplier = null;
    }

    public synchronized void setDoh(Supplier<Doh> supplier) {
        this.supplier = supplier;
    }

    public synchronized void clear() {
        map.clear();
        resolved.clear();
        rulesJson = "[]";
    }

    public synchronized void addAll(List<String> hosts) {
        map.putAll(hosts.stream().filter(Objects::nonNull).map(host -> host.split("=", 2)).filter(splits -> splits.length == 2).collect(Collectors.toMap(s -> s[0].trim(), s -> s[1].trim(), (oldHost, newHost) -> newHost)));
        rebuildRules();
    }

    private String get(String hostname) {
        String cached = resolved.get(hostname);
        if (cached != null) return cached;
        String target = RustCore.resolveDns(hostname, rulesJson);
        if (target == null) target = getJava(hostname);
        if (resolved.size() > 512) resolved.clear();
        resolved.put(hostname, target);
        return target;
    }

    private String getJava(String hostname) {
        String target = map.get(hostname);
        if (target != null) return target;
        for (Map.Entry<String, String> entry : map.entrySet()) if (Util.containOrMatch(hostname, entry.getKey())) return entry.getValue();
        return hostname;
    }

    private void rebuildRules() {
        JsonArray rules = new JsonArray();
        for (Map.Entry<String, String> entry : map.entrySet()) {
            JsonObject rule = new JsonObject();
            rule.addProperty("pattern", entry.getKey());
            rule.addProperty("target", entry.getValue());
            rules.add(rule);
        }
        rulesJson = rules.toString();
        resolved.clear();
    }

    @NonNull
    @Override
    public List<InetAddress> lookup(@NonNull String hostname) throws UnknownHostException {
        Supplier<Doh> supplier = this.supplier;
        if (supplier != null) initDoh(supplier);
        return (doh != null ? doh : Dns.SYSTEM).lookup(get(hostname));
    }

    private synchronized void initDoh(Supplier<Doh> supplier) {
        if (supplier != this.supplier) return;
        setDoh(supplier.get());
    }
}
