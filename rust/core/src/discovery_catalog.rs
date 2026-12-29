//! Douban discovery request planning: web/mobile fallbacks, provider tags, pagination and the
//! ten-minute web refusal window. OkHttp, headers and the request objects stay on Android.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const API: &str = "https://m.douban.com/rexxar/api/v2/";
const PAGE_SIZE: i32 = 20;
const WEB_BLOCK_NANOS: i64 = 600_000_000_000;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(default)]
    pub tab: i32,
    #[serde(default)]
    pub values: BTreeMap<String, String>,
}

impl State {
    fn value(&self, key: &str) -> &str {
        self.values.get(key).map(String::as_str).unwrap_or("")
    }
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub url: String,
    pub start: i32,
    pub page_size: i32,
    pub fallback: Option<Box<Request>>,
}

impl Request {
    fn new(url: String, start: i32) -> Self {
        Self {
            url,
            start,
            page_size: PAGE_SIZE,
            fallback: None,
        }
    }

    fn with_fallback(url: String, start: i32, fallback: Request) -> Self {
        Self {
            url,
            start,
            page_size: PAGE_SIZE,
            fallback: Some(Box::new(fallback)),
        }
    }
}

fn encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        match *byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'*' | b'_' => {
                encoded.push(*byte as char)
            }
            b' ' => encoded.push_str("%20"),
            byte => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

pub fn refused(code: i32) -> bool {
    matches!(code, 403 | 418 | 429)
}

pub fn web_blocked_until(now: i64) -> i64 {
    now.wrapping_add(WEB_BLOCK_NANOS)
}

pub fn fallback_effective(fallback_present: bool, now: i64, blocked_until: i64) -> bool {
    fallback_present && now.wrapping_sub(blocked_until) < 0
}

fn search(request_type: &str, tag: &str, sort: &str, start: i32) -> Request {
    let url = format!(
        "https://movie.douban.com/j/search_subjects?type={request_type}&tag={}&sort={sort}&page_limit={PAGE_SIZE}&page_start={start}",
        encode(tag)
    );
    Request::with_fallback(url, start, mobile(request_type, tag, sort, start))
}

fn mobile(request_type: &str, tag: &str, sort: &str, start: i32) -> Request {
    if request_type == "tv" {
        return recent("tv", "tv", start);
    }
    let category = match sort {
        "time" => "最新",
        "rank" => "豆瓣高分",
        _ => "热门",
    };
    let region = if tag == "热门" { "全部" } else { tag };
    Request::new(
        format!(
            "{API}subject/recent_hot/movie?category={}&type={}&start={start}&limit={PAGE_SIZE}",
            encode(category),
            encode(region)
        ),
        start,
    )
}

fn recent(category: &str, request_type: &str, start: i32) -> Request {
    Request::new(
        format!(
            "{API}subject/recent_hot/tv?category={category}&type={request_type}&start={start}&limit={PAGE_SIZE}"
        ),
        start,
    )
}

fn filtered(state: &State, start: i32) -> Request {
    let mut categories = IndexMap::new();
    let mut tags = Vec::new();
    let genre = if state.tab == 4 {
        state.value("genre")
    } else if state.value("type") == "综艺" {
        state.value("show_form")
    } else {
        state.value("tv_form")
    };
    categories.insert("类型", genre);
    if state.tab == 5 && !state.value("type").is_empty() {
        categories.insert("形式", state.value("type"));
    }
    categories.insert("地区", state.value("region"));
    if !genre.is_empty() {
        tags.push(genre);
    } else if state.tab == 5 && !state.value("type").is_empty() {
        tags.push(state.value("type"));
    }
    for key in ["region", "year", "platform", "content"] {
        if !state.value(key).is_empty() {
            tags.push(state.value(key));
        }
    }
    let categories = serde_json::to_string(&categories).unwrap_or_else(|_| "{}".to_string());
    Request::new(
        format!(
            "{API}{}/recommend?refresh=0&start={start}&count={PAGE_SIZE}&sort={}&selected_categories={}&tags={}&score_range=0%2C10&uncollect=false",
            if state.tab == 4 { "movie" } else { "tv" },
            state.value("sort"),
            encode(&categories),
            encode(&tags.join(","))
        ),
        start,
    )
}

pub fn requests(state: &State, page: i32) -> Vec<Request> {
    let start = page.max(0) * PAGE_SIZE;
    match state.tab {
        0 => vec![
            search("movie", "热门", "recommend", start),
            search("tv", "热门", "recommend", start),
        ],
        1 => vec![search(
            "movie",
            if state.value("region").is_empty() {
                "热门"
            } else {
                state.value("region")
            },
            state.value("sort"),
            start,
        )],
        2 => vec![recent("tv", state.value("category"), start)],
        3 => vec![recent("show", state.value("category"), start)],
        4 | 5 => vec![filtered(state, start)],
        6 | 7 => vec![Request::new(
            format!(
                "{API}subject_collection/{}/items?start={start}&count={PAGE_SIZE}",
                state.value("rank")
            ),
            start,
        )],
        _ => Vec::new(),
    }
}

pub fn requests_json(state_json: &str, page: i32) -> Result<String, String> {
    let state: State = serde_json::from_str(state_json).map_err(|error| error.to_string())?;
    serde_json::to_string(&requests(&state, page)).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(tab: i32, values: &[(&str, &str)]) -> State {
        State {
            tab,
            values: values
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
        }
    }

    fn query(url: &str) -> BTreeMap<String, String> {
        let Some((_, query)) = url.split_once('?') else {
            return BTreeMap::new();
        };
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .map(|(key, value)| (key.to_string(), percent_decode(value)))
            .collect()
    }

    fn percent_decode(value: &str) -> String {
        let bytes = value.as_bytes();
        let mut out = Vec::new();
        let mut index = 0;
        while index < bytes.len() {
            if bytes[index] == b'%' && index + 2 < bytes.len() {
                let text = &value[index + 1..index + 3];
                out.push(u8::from_str_radix(text, 16).unwrap_or(b'%'));
                index += 3;
            } else {
                out.push(bytes[index]);
                index += 1;
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn movie_web_search_carries_sort_region_and_offset_with_mobile_fallback() {
        let request = requests(&state(1, &[("sort", "time"), ("region", "华语")]), 2).remove(0);
        let values = query(&request.url);
        assert_eq!("movie", values["type"]);
        assert_eq!("华语", values["tag"]);
        assert_eq!("time", values["sort"]);
        assert_eq!("40", values["page_start"]);
        assert_eq!(40, request.start);
        let fallback = request.fallback.unwrap();
        assert!(fallback.url.contains("subject/recent_hot/movie"));
        assert!(fallback.url.contains("category=%E6%9C%80%E6%96%B0"));
    }

    #[test]
    fn home_has_movie_and_tv_requests_and_tv_search_falls_back_to_recent_tv() {
        let home = requests(&state(0, &[]), 0);
        assert_eq!(2, home.len());
        assert_eq!("movie", query(&home[0].url)["type"]);
        assert_eq!("tv", query(&home[1].url)["type"]);
        let fallback = home[1].fallback.as_ref().unwrap();
        assert!(fallback.url.contains("recent_hot/tv?category=tv&type=tv"));
    }

    #[test]
    fn provider_categories_survive_exactly() {
        let series = requests(&state(2, &[("category", "tv_animation")]), 1).remove(0);
        let values = query(&series.url);
        assert_eq!("tv", values["category"]);
        assert_eq!("tv_animation", values["type"]);
        let variety = requests(&state(3, &[("category", "show_foreign")]), 0).remove(0);
        let values = query(&variety.url);
        assert_eq!("show", values["category"]);
        assert_eq!("show_foreign", values["type"]);
    }

    #[test]
    fn complete_filters_use_real_tags_and_a_separate_sort() {
        let movie = requests(
            &state(
                4,
                &[
                    ("genre", "喜剧"),
                    ("region", "日本"),
                    ("year", "2025"),
                    ("sort", "S"),
                ],
            ),
            0,
        )
        .remove(0);
        let values = query(&movie.url);
        assert_eq!("S", values["sort"]);
        assert_eq!("喜剧,日本,2025", values["tags"]);
        assert_eq!(
            "{\"类型\":\"喜剧\",\"地区\":\"日本\"}",
            values["selected_categories"]
        );
        let tv = requests(
            &state(
                5,
                &[
                    ("tv_form", "爱情"),
                    ("show_form", "真人秀"),
                    ("type", "综艺"),
                    ("region", "国外"),
                    ("platform", "Netflix"),
                    ("year", "90年代"),
                ],
            ),
            0,
        )
        .remove(0);
        let values = query(&tv.url);
        assert_eq!("真人秀,国外,90年代,Netflix", values["tags"]);
        assert_eq!(
            "{\"类型\":\"真人秀\",\"形式\":\"综艺\",\"地区\":\"国外\"}",
            values["selected_categories"]
        );
    }

    #[test]
    fn adult_tag_combines_with_genre_region_year_sort_and_raw_offset() {
        let request = requests(
            &state(
                4,
                &[
                    ("content", "情色"),
                    ("genre", "喜剧"),
                    ("region", "美国"),
                    ("year", "90年代"),
                    ("sort", "S"),
                ],
            ),
            1,
        )
        .remove(0);
        let values = query(&request.url);
        assert_eq!("喜剧,美国,90年代,情色", values["tags"]);
        assert_eq!("S", values["sort"]);
        assert_eq!("20", values["start"]);
        assert_eq!(
            "{\"类型\":\"喜剧\",\"地区\":\"美国\"}",
            values["selected_categories"]
        );
    }

    #[test]
    fn rankings_use_the_declared_collection_without_search_sorting() {
        for tab in [6, 7] {
            let request = requests(&state(tab, &[("rank", "movie_top250")]), 0).remove(0);
            assert!(request
                .url
                .contains("/subject_collection/movie_top250/items?"));
            assert!(!request.url.contains("sort="));
            assert!(!request.url.contains("search_subjects"));
        }
    }

    #[test]
    fn negative_pages_start_at_zero_and_unknown_tabs_are_empty() {
        let request = requests(&state(2, &[("category", "tv")]), -3).remove(0);
        assert_eq!(0, request.start);
        assert!(request.url.contains("start=0&"));
        assert!(requests(&state(9, &[]), 0).is_empty());
    }

    #[test]
    fn refusal_codes_and_the_ten_minute_window_are_explicit() {
        assert!(refused(403));
        assert!(refused(418));
        assert!(refused(429));
        assert!(!refused(404));
        let now = 1_000_000;
        let until = web_blocked_until(now);
        assert_eq!(now + WEB_BLOCK_NANOS, until);
        assert!(fallback_effective(true, now + 1, until));
        assert!(!fallback_effective(false, now + 1, until));
        assert!(!fallback_effective(true, until, until));
    }
}
