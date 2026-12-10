use serde_json::{json, Map, Value};

use crate::config::model::AppConfig;
use crate::models::{Area, CookiePair, ParentArea, Stream};

const MAX_STRING_LENGTH: usize = 2_048;
const MAX_TOKEN_LENGTH: usize = 8_192;
const MAX_COOKIES: usize = 512;
const MAX_STREAMS: usize = 64;
const MAX_PARENT_AREAS: usize = 200;
const MAX_CHILD_AREAS: usize = 200;
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
const COOKIE_PUNCTUATION: &[u8] = b"!#$%&'*+-.^_|~";

#[derive(Debug, Default)]
pub struct Secrets {
    pub cookies: Vec<CookiePair>,
    pub room_token: String,
    pub streams: Vec<Stream>,
}

fn object(value: Option<&Value>) -> Option<&Map<String, Value>> {
    value.and_then(Value::as_object)
}

fn read_string(value: Option<&Value>, fallback: &str, max_length: usize) -> String {
    match value.and_then(Value::as_str) {
        Some(text) => text.chars().take(max_length).collect(),
        None => fallback.to_owned(),
    }
}

fn read_nullable_string(value: Option<&Value>, max_length: usize) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(|text| text.chars().take(max_length).collect())
}

fn read_identifier(value: Option<&Value>, max_length: usize) -> String {
    match value {
        Some(Value::String(text)) => text.trim().chars().take(max_length).collect(),
        Some(Value::Number(number)) => {
            if let Some(value) = number.as_u64() {
                value.to_string()
            } else if let Some(value) = number.as_f64() {
                (value.trunc() as i64).to_string()
            } else {
                String::new()
            }
        }
        _ => String::new(),
    }
}

fn read_u64(value: Option<&Value>, fallback: u64, min: u64, max: u64) -> u64 {
    let parsed = match value {
        Some(Value::Number(number)) => number.as_u64(),
        Some(Value::String(text)) => text.parse::<u64>().ok(),
        _ => None,
    };

    parsed.unwrap_or(fallback).clamp(min, max)
}

fn read_bool(value: Option<&Value>, fallback: bool) -> bool {
    value.and_then(Value::as_bool).unwrap_or(fallback)
}

fn is_valid_cookie_name(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || byte == 96 || COOKIE_PUNCTUATION.contains(&byte)
        })
}

fn has_control_characters(value: &str) -> bool {
    value
        .bytes()
        .any(|byte| byte == b'\r' || byte == b'\n' || byte == 0)
}

pub fn parse_cookie_header(raw: &str) -> Vec<CookiePair> {
    let cookies = raw
        .split(';')
        .filter_map(|pair| {
            let (name, value) = pair.trim().split_once('=')?;
            let name = name.trim();
            let value = value.trim();
            if name.is_empty() || value.is_empty() {
                return None;
            }
            Some(CookiePair {
                name: name.to_owned(),
                value: value.to_owned(),
            })
        })
        .collect::<Vec<_>>();

    match serde_json::to_value(cookies) {
        Ok(value) => sanitize_cookies(Some(&value)),
        Err(_) => Vec::new(),
    }
}

pub fn sanitize_cookies(value: Option<&Value>) -> Vec<CookiePair> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut cookies = Vec::new();
    for item in items.iter().take(MAX_COOKIES) {
        let Some(item) = item.as_object() else {
            continue;
        };

        let name = read_string(item.get("name"), "", 256);
        let name = name.trim();
        let value = read_string(item.get("value"), "", MAX_TOKEN_LENGTH);
        if !is_valid_cookie_name(name)
            || value.is_empty()
            || has_control_characters(&value)
            || cookies
                .iter()
                .any(|cookie: &CookiePair| cookie.name == name)
        {
            continue;
        }

        cookies.push(CookiePair {
            name: name.to_owned(),
            value,
        });
    }

    cookies
}

fn sanitize_history(value: Option<&Value>, max_length: usize) -> Vec<String> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut history = Vec::new();
    for item in items {
        let text = match item {
            Value::String(text) => text.trim().chars().take(max_length).collect::<String>(),
            Value::Number(number) => number.to_string(),
            _ => continue,
        };
        if text.is_empty() || history.contains(&text) {
            continue;
        }

        history.push(text);
        if history.len() >= AppConfig::MAX_HISTORY_ITEMS {
            break;
        }
    }

    history
}

fn sanitize_streams(value: Option<&Value>) -> Vec<Stream> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut streams = Vec::new();
    for item in items.iter().take(MAX_STREAMS) {
        let Some(item) = item.as_object() else {
            continue;
        };

        let kind = read_string(item.get("type"), "", 64);
        let address = read_string(item.get("address"), "", MAX_STRING_LENGTH);
        let key = read_string(item.get("key"), "", MAX_TOKEN_LENGTH);
        if kind.is_empty() || address.is_empty() || key.is_empty() {
            continue;
        }

        streams.push(Stream { kind, address, key });
    }

    streams
}

fn sanitize_area(value: &Value) -> Option<Area> {
    let item = value.as_object()?;
    let id = read_identifier(item.get("id"), 64);
    let name = read_string(item.get("name"), "", 512);
    if id.is_empty() || name.is_empty() {
        return None;
    }

    Some(Area { id, name })
}

fn sanitize_area_list(value: Option<&Value>) -> Vec<ParentArea> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut parents = Vec::new();
    for item in items.iter().take(MAX_PARENT_AREAS) {
        let Some(parent) = item.as_object() else {
            continue;
        };

        let id = read_identifier(parent.get("id"), 64);
        let name = read_string(parent.get("name"), "", 512);
        if id.is_empty() || name.is_empty() {
            continue;
        }

        let list = parent
            .get("list")
            .and_then(Value::as_array)
            .map(|children| {
                children
                    .iter()
                    .take(MAX_CHILD_AREAS)
                    .filter_map(sanitize_area)
                    .collect()
            })
            .unwrap_or_default();

        parents.push(ParentArea { id, name, list });
    }

    parents
}

fn sanitize_relay_key(value: Option<&Value>) -> String {
    let key = read_string(value, "", 64)
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || *character == '-' || *character == '_'
        })
        .collect::<String>();

    if key.is_empty() {
        AppConfig::default().relay_stream_key
    } else {
        key
    }
}

pub fn sanitize_public(value: Option<&Value>) -> AppConfig {
    let defaults = AppConfig::default();
    let source = object(value);
    let get = |key: &str| source.and_then(|source| source.get(key));

    let area_list = sanitize_area_list(get("areaList"));
    let area_id = read_identifier(get("areaId"), 64);
    let mut category_id = read_identifier(get("categoryId"), 64);

    // Older versions stored a numeric parent id in categoryId. Rebuild the
    // category from the selected child area so the choice survives a restart.
    if category_id.is_empty() && !area_id.is_empty() {
        if let Some(parent) = area_list
            .iter()
            .find(|parent| parent.list.iter().any(|area| area.id == area_id))
        {
            category_id.clone_from(&parent.id);
        }
    }

    let mut area_history = sanitize_history(get("areaHistory"), 64);
    if !area_list.is_empty() {
        area_history.retain(|id| {
            area_list
                .iter()
                .any(|parent| parent.list.iter().any(|area| &area.id == id))
        });
    }

    AppConfig {
        cookies: Vec::new(),
        area_list,
        theme: if get("theme").and_then(Value::as_str) == Some("dark") {
            "dark".to_owned()
        } else {
            "light".to_owned()
        },
        uid: read_u64(get("uid"), 0, 0, MAX_SAFE_INTEGER),
        avatar: read_nullable_string(get("avatar"), MAX_STRING_LENGTH),
        username: read_nullable_string(get("username"), MAX_STRING_LENGTH),
        room_id: read_u64(get("roomId"), 0, 0, MAX_SAFE_INTEGER),
        room_title: read_string(get("roomTitle"), "", MAX_STRING_LENGTH),
        title_history: sanitize_history(get("titleHistory"), 100),
        category_id,
        area_id,
        area_history,
        img_url: read_string(get("img_url"), "", 512),
        sub_url: read_string(get("sub_url"), "", 512),
        room_token: String::new(),
        is_open_live: read_bool(get("isOpenLive"), defaults.is_open_live),
        streams: Vec::new(),
        danmaku_sync_with_live: read_bool(
            get("danmakuSyncWithLive"),
            defaults.danmaku_sync_with_live,
        ),
        danmaku_auto_connect_on_start: read_bool(
            get("danmakuAutoConnectOnStart"),
            defaults.danmaku_auto_connect_on_start,
        ),
        close_to_tray: read_bool(get("closeToTray"), defaults.close_to_tray),
        relay_enabled: read_bool(get("relayEnabled"), defaults.relay_enabled),
        relay_port: read_u64(get("relayPort"), defaults.relay_port as u64, 1024, 65535) as u16,
        relay_stream_key: sanitize_relay_key(get("relayStreamKey")),
        relay_auto_start_live: read_bool(get("relayAutoStartLive"), defaults.relay_auto_start_live),
        relay_auto_stop_live: read_bool(get("relayAutoStopLive"), defaults.relay_auto_stop_live),
        live_protocol_agreed: read_bool(get("liveProtocolAgreed"), defaults.live_protocol_agreed),
    }
}

pub fn sanitize_secrets(value: Option<&Value>) -> Secrets {
    let source = object(value);

    Secrets {
        cookies: sanitize_cookies(source.and_then(|source| source.get("cookies"))),
        room_token: read_string(
            source.and_then(|source| source.get("roomToken")),
            "",
            MAX_TOKEN_LENGTH,
        ),
        streams: sanitize_streams(source.and_then(|source| source.get("streams"))),
    }
}

pub fn apply_secrets(mut config: AppConfig, secrets: Secrets) -> AppConfig {
    config.cookies = secrets.cookies;
    config.room_token = secrets.room_token;
    config.streams = secrets.streams;
    config
}

/// Re-validates an in-memory config, for example after a UI patch. Secret
/// fields are preserved through the secret sanitizer.
pub fn normalize(config: &AppConfig) -> AppConfig {
    let value = serde_json::to_value(config).unwrap_or(Value::Null);
    apply_secrets(
        sanitize_public(Some(&value)),
        sanitize_secrets(Some(&value)),
    )
}

pub fn split_config(config: &AppConfig) -> (Value, Value) {
    let mut public = serde_json::to_value(config).unwrap_or(Value::Null);
    let cookies = public
        .as_object_mut()
        .and_then(|object| object.remove("cookies"))
        .unwrap_or_else(|| json!([]));
    let room_token = public
        .as_object_mut()
        .and_then(|object| object.remove("roomToken"))
        .unwrap_or_else(|| json!(""));
    let streams = public
        .as_object_mut()
        .and_then(|object| object.remove("streams"))
        .unwrap_or_else(|| json!([]));

    (
        public,
        json!({
            "cookies": cookies,
            "roomToken": room_token,
            "streams": streams,
        }),
    )
}

/// Moves secret fields found in the legacy public config into the secret store.
pub fn migrate_legacy_secrets(public: &mut Value, secrets: &mut Value) {
    let Some(public_object) = public.as_object_mut() else {
        return;
    };
    let Some(secret_object) = secrets.as_object_mut() else {
        return;
    };

    for key in ["cookies", "roomToken", "streams"] {
        if secret_object.contains_key(key) {
            continue;
        }
        if let Some(value) = public_object.remove(key) {
            secret_object.insert(key.to_owned(), value);
        }
    }
}

pub fn has_legacy_secrets(public: &Value) -> bool {
    public.as_object().is_some_and(|object| {
        ["cookies", "roomToken", "streams"]
            .iter()
            .any(|key| object.contains_key(*key))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_live_protocol_agreement() {
        let config = AppConfig {
            live_protocol_agreed: true,
            ..AppConfig::default()
        };
        assert!(normalize(&config).live_protocol_agreed);

        let config = AppConfig::default();
        assert!(!normalize(&config).live_protocol_agreed);
    }

    #[test]
    fn sanitizes_cookies() {
        let cookies = sanitize_cookies(Some(&json!([
            {"name": "SESSDATA", "value": "ok"},
            {"name": "SESSDATA", "value": "duplicate"},
            {"name": "bad name", "value": "x"},
            {"name": "CTRL", "value": "a\nb"},
            {"name": "bili_jct", "value": ""},
            {"name": "DedeUserID", "value": "42"}
        ])));

        assert_eq!(cookies.len(), 2);
        assert_eq!(cookies[0].name, "SESSDATA");
        assert_eq!(cookies[0].value, "ok");
        assert_eq!(cookies[1].name, "DedeUserID");
    }

    #[test]
    fn repairs_category_from_selected_area() {
        let config = sanitize_public(Some(&json!({
            "areaList": [
                {"id": 1, "name": "娱乐", "list": [{"id": "11", "name": "唱见"}]}
            ],
            "areaId": "11",
            "categoryId": ""
        })));

        assert_eq!(config.category_id, "1");
        assert_eq!(config.area_id, "11");
    }

    #[test]
    fn sanitizes_history_lists() {
        let config = sanitize_public(Some(&json!({
            "areaList": [
                {"id": 1, "name": "娱乐", "list": [{"id": "11", "name": "唱见"}]}
            ],
            "titleHistory": ["标题A", "标题A", "", "标题B"],
            "areaHistory": ["11", "999", 11]
        })));

        assert_eq!(config.title_history, vec!["标题A", "标题B"]);
        assert_eq!(config.area_history, vec!["11"]);
    }

    #[test]
    fn clamps_numbers_and_defaults_theme() {
        let config = sanitize_public(Some(&json!({
            "theme": "rainbow",
            "relayPort": 80,
            "uid": -1
        })));

        assert_eq!(config.theme, "light");
        assert_eq!(config.relay_port, 1024);
        assert_eq!(config.uid, 0);
    }

    #[test]
    fn sanitizes_relay_key() {
        let config = sanitize_public(Some(&json!({"relayStreamKey": "bad key/../x"})));
        assert_eq!(config.relay_stream_key, "badkeyx");

        let fallback = sanitize_public(Some(&json!({"relayStreamKey": "!!!"})));
        assert_eq!(fallback.relay_stream_key, "hime");
    }

    #[test]
    fn split_removes_secrets_from_public_file() {
        let config = AppConfig {
            cookies: vec![CookiePair {
                name: "SESSDATA".to_owned(),
                value: "secret".to_owned(),
            }],
            room_token: "token".to_owned(),
            streams: vec![Stream {
                kind: "rtmp".to_owned(),
                address: "rtmp://example".to_owned(),
                key: "key".to_owned(),
            }],
            ..AppConfig::default()
        };

        let (public, secrets) = split_config(&config);

        assert!(public.get("cookies").is_none());
        assert!(public.get("roomToken").is_none());
        assert!(public.get("streams").is_none());
        assert_eq!(secrets["roomToken"], "token");
        assert_eq!(secrets["cookies"][0]["name"], "SESSDATA");
    }

    #[test]
    fn normalize_revalidates_patch_values_and_keeps_secrets() {
        let config = AppConfig {
            theme: "rainbow".to_owned(),
            relay_port: 80,
            room_token: "token".to_owned(),
            cookies: vec![CookiePair {
                name: "SESSDATA".to_owned(),
                value: "secret".to_owned(),
            }],
            ..AppConfig::default()
        };

        let normalized = normalize(&config);

        assert_eq!(normalized.theme, "light");
        assert_eq!(normalized.relay_port, 1024);
        assert_eq!(normalized.room_token, "token");
        assert_eq!(normalized.cookies.len(), 1);
    }

    #[test]
    fn migrates_legacy_secret_fields() {
        let mut public = json!({
            "uid": 1,
            "roomToken": "legacy",
            "cookies": [{"name": "SESSDATA", "value": "x"}],
            "streams": []
        });
        let mut secrets = json!({});

        migrate_legacy_secrets(&mut public, &mut secrets);

        assert!(public.get("roomToken").is_none());
        assert_eq!(secrets["roomToken"], "legacy");
        assert!(!has_legacy_secrets(&public));
    }
}
