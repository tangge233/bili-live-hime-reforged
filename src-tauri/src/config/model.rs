use serde::{Deserialize, Serialize};

use crate::models::{CookiePair, ParentArea, Stream};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub cookies: Vec<CookiePair>,
    pub area_list: Vec<ParentArea>,
    pub theme: String,
    pub uid: u64,
    pub avatar: Option<String>,
    pub username: Option<String>,
    pub room_id: u64,
    pub room_title: String,
    pub title_history: Vec<String>,
    pub category_id: String,
    pub area_id: String,
    pub area_history: Vec<String>,
    #[serde(rename = "img_url")]
    pub img_url: String,
    #[serde(rename = "sub_url")]
    pub sub_url: String,
    pub room_token: String,
    pub is_open_live: bool,
    pub streams: Vec<Stream>,
    pub danmaku_sync_with_live: bool,
    pub danmaku_auto_connect_on_start: bool,
    pub close_to_tray: bool,
    pub relay_enabled: bool,
    pub relay_port: u16,
    pub relay_stream_key: String,
    pub relay_auto_start_live: bool,
    pub relay_auto_stop_live: bool,
    pub live_protocol_agreed: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            cookies: Vec::new(),
            area_list: Vec::new(),
            theme: "light".to_owned(),
            uid: 0,
            avatar: None,
            username: None,
            room_id: 0,
            room_title: String::new(),
            title_history: Vec::new(),
            category_id: String::new(),
            area_id: String::new(),
            area_history: Vec::new(),
            img_url: String::new(),
            sub_url: String::new(),
            room_token: String::new(),
            is_open_live: false,
            streams: Vec::new(),
            danmaku_sync_with_live: true,
            danmaku_auto_connect_on_start: true,
            close_to_tray: true,
            relay_enabled: false,
            relay_port: 1935,
            relay_stream_key: "hime".to_owned(),
            relay_auto_start_live: true,
            relay_auto_stop_live: true,
            live_protocol_agreed: false,
        }
    }
}

/// Serialized view of the config sent to the WebView. Secrets stay in the
/// Rust backend; the UI only gets a readiness flag for the danmaku token.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrontendConfig {
    pub area_list: Vec<ParentArea>,
    pub theme: String,
    pub uid: u64,
    pub avatar: Option<String>,
    pub username: Option<String>,
    pub room_id: u64,
    pub room_title: String,
    pub title_history: Vec<String>,
    pub category_id: String,
    pub area_id: String,
    pub area_history: Vec<String>,
    #[serde(rename = "img_url")]
    pub img_url: String,
    #[serde(rename = "sub_url")]
    pub sub_url: String,
    pub room_token_ready: bool,
    pub is_open_live: bool,
    pub streams: Vec<Stream>,
    pub danmaku_sync_with_live: bool,
    pub danmaku_auto_connect_on_start: bool,
    pub close_to_tray: bool,
    pub relay_enabled: bool,
    pub relay_port: u16,
    pub relay_stream_key: String,
    pub relay_auto_start_live: bool,
    pub relay_auto_stop_live: bool,
    pub live_protocol_agreed: bool,
}

impl From<&AppConfig> for FrontendConfig {
    fn from(config: &AppConfig) -> Self {
        Self {
            area_list: config.area_list.clone(),
            theme: config.theme.clone(),
            uid: config.uid,
            avatar: config.avatar.clone(),
            username: config.username.clone(),
            room_id: config.room_id,
            room_title: config.room_title.clone(),
            title_history: config.title_history.clone(),
            category_id: config.category_id.clone(),
            area_id: config.area_id.clone(),
            area_history: config.area_history.clone(),
            img_url: config.img_url.clone(),
            sub_url: config.sub_url.clone(),
            room_token_ready: config.uid != 0
                && config.room_id != 0
                && !config.room_token.is_empty(),
            is_open_live: config.is_open_live,
            streams: config.streams.clone(),
            danmaku_sync_with_live: config.danmaku_sync_with_live,
            danmaku_auto_connect_on_start: config.danmaku_auto_connect_on_start,
            close_to_tray: config.close_to_tray,
            relay_enabled: config.relay_enabled,
            relay_port: config.relay_port,
            relay_stream_key: config.relay_stream_key.clone(),
            relay_auto_start_live: config.relay_auto_start_live,
            relay_auto_stop_live: config.relay_auto_stop_live,
            live_protocol_agreed: config.live_protocol_agreed,
        }
    }
}

impl AppConfig {
    /// Upper bound for both title and area history lists.
    pub const MAX_HISTORY_ITEMS: usize = 12;

    pub fn is_authenticated(&self) -> bool {
        self.cookie("SESSDATA").is_some() && self.cookie("bili_jct").is_some()
    }

    pub fn cookie(&self, name: &str) -> Option<&str> {
        self.cookies
            .iter()
            .find(|cookie| cookie.name == name)
            .map(|cookie| cookie.value.as_str())
    }

    pub fn cookie_string(&self) -> String {
        self.cookies
            .iter()
            .map(|cookie| format!("{}={}", cookie.name, cookie.value))
            .collect::<Vec<_>>()
            .join("; ")
    }

    pub fn remember_title(&mut self, title: &str) {
        push_recent(&mut self.title_history, title);
    }

    pub fn remember_area(&mut self, area_id: &str) {
        push_recent(&mut self.area_history, area_id);
    }

    pub fn forget_title(&mut self, title: &str) {
        self.title_history.retain(|item| item != title);
    }

    pub fn forget_area(&mut self, area_id: &str) {
        self.area_history.retain(|item| item != area_id);
    }

    /// Returns whether any stored value actually changed.
    pub fn merge_cookies(&mut self, cookies: &[CookiePair]) -> bool {
        let mut changed = false;

        for cookie in cookies {
            if let Some(existing) = self
                .cookies
                .iter_mut()
                .find(|existing| existing.name == cookie.name)
            {
                if existing.value != cookie.value {
                    existing.value.clone_from(&cookie.value);
                    changed = true;
                }
            } else {
                self.cookies.push(cookie.clone());
                changed = true;
            }
        }

        changed
    }

    /// Clears account-bound fields while keeping local preferences.
    pub fn clear_auth(&mut self) {
        let preserved = Self {
            area_list: std::mem::take(&mut self.area_list),
            theme: std::mem::take(&mut self.theme),
            danmaku_sync_with_live: self.danmaku_sync_with_live,
            danmaku_auto_connect_on_start: self.danmaku_auto_connect_on_start,
            close_to_tray: self.close_to_tray,
            relay_enabled: self.relay_enabled,
            relay_port: self.relay_port,
            relay_stream_key: std::mem::take(&mut self.relay_stream_key),
            relay_auto_start_live: self.relay_auto_start_live,
            relay_auto_stop_live: self.relay_auto_stop_live,
            live_protocol_agreed: self.live_protocol_agreed,
            title_history: std::mem::take(&mut self.title_history),
            area_history: std::mem::take(&mut self.area_history),
            ..Self::default()
        };

        *self = preserved;
    }
}

/// Moves a value to the front, drops duplicates and caps the list length.
fn push_recent(list: &mut Vec<String>, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        return;
    }

    list.retain(|item| item != value);
    list.insert(0, value.to_owned());
    list.truncate(AppConfig::MAX_HISTORY_ITEMS);
}

/// User-editable fields only. Credentials, stream keys, account identity and
/// live state are owned by the backend and cannot be patched by the WebView.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ConfigPatch {
    pub theme: Option<String>,
    pub room_title: Option<String>,
    pub category_id: Option<String>,
    pub area_id: Option<String>,
    pub danmaku_sync_with_live: Option<bool>,
    pub danmaku_auto_connect_on_start: Option<bool>,
    pub close_to_tray: Option<bool>,
    pub relay_enabled: Option<bool>,
    pub relay_port: Option<u16>,
    pub relay_stream_key: Option<String>,
    pub relay_auto_start_live: Option<bool>,
    pub relay_auto_stop_live: Option<bool>,
    pub live_protocol_agreed: Option<bool>,
}

impl ConfigPatch {
    pub fn apply(self, config: &mut AppConfig) {
        if let Some(value) = self.theme {
            config.theme = value;
        }
        if let Some(value) = self.room_title {
            config.room_title = value;
        }
        if let Some(value) = self.category_id {
            config.category_id = value;
        }
        if let Some(value) = self.area_id {
            config.area_id = value;
        }
        if let Some(value) = self.danmaku_sync_with_live {
            config.danmaku_sync_with_live = value;
        }
        if let Some(value) = self.danmaku_auto_connect_on_start {
            config.danmaku_auto_connect_on_start = value;
        }
        if let Some(value) = self.close_to_tray {
            config.close_to_tray = value;
        }
        if let Some(value) = self.relay_enabled {
            config.relay_enabled = value;
        }
        if let Some(value) = self.relay_port {
            config.relay_port = value;
        }
        if let Some(value) = self.relay_stream_key {
            config.relay_stream_key = value;
        }
        if let Some(value) = self.relay_auto_start_live {
            config.relay_auto_start_live = value;
        }
        if let Some(value) = self.relay_auto_stop_live {
            config.relay_auto_stop_live = value;
        }
        if let Some(value) = self.live_protocol_agreed {
            config.live_protocol_agreed = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_cookies_by_name() {
        let mut config = AppConfig::default();
        assert!(config.merge_cookies(&[CookiePair {
            name: "SESSDATA".to_owned(),
            value: "one".to_owned(),
        }]));
        assert!(config.merge_cookies(&[CookiePair {
            name: "SESSDATA".to_owned(),
            value: "two".to_owned(),
        }]));
        assert!(!config.merge_cookies(&[CookiePair {
            name: "SESSDATA".to_owned(),
            value: "two".to_owned(),
        }]));

        assert_eq!(config.cookies.len(), 1);
        assert_eq!(config.cookie("SESSDATA"), Some("two"));
        assert_eq!(config.cookie_string(), "SESSDATA=two");
    }

    #[test]
    fn clears_account_fields_but_keeps_preferences() {
        let mut config = AppConfig {
            uid: 42,
            username: Some("user".to_owned()),
            theme: "dark".to_owned(),
            room_title: "title".to_owned(),
            relay_port: 2000,
            cookies: vec![CookiePair {
                name: "SESSDATA".to_owned(),
                value: "secret".to_owned(),
            }],
            ..AppConfig::default()
        };

        config.clear_auth();

        assert_eq!(config.uid, 0);
        assert_eq!(config.username, None);
        assert_eq!(config.theme, "dark");
        assert_eq!(config.relay_port, 2000);
        assert!(config.cookies.is_empty());
        assert_eq!(config.room_title, "");
    }

    #[test]
    fn remembers_history_most_recent_first() {
        let mut config = AppConfig::default();
        config.remember_title("标题一");
        config.remember_title("标题二");
        config.remember_title("标题一");
        config.remember_area("11");
        config.remember_area("11");

        assert_eq!(config.title_history, vec!["标题一", "标题二"]);
        assert_eq!(config.area_history, vec!["11"]);

        config.forget_title("标题一");
        config.forget_area("11");
        assert_eq!(config.title_history, vec!["标题二"]);
        assert!(config.area_history.is_empty());
    }

    #[test]
    fn caps_history_length() {
        let mut config = AppConfig::default();
        for index in 0..(AppConfig::MAX_HISTORY_ITEMS + 3) {
            config.remember_area(&index.to_string());
        }

        assert_eq!(config.area_history.len(), AppConfig::MAX_HISTORY_ITEMS);
        assert_eq!(
            config.area_history[0],
            (AppConfig::MAX_HISTORY_ITEMS + 2).to_string()
        );
    }

    #[test]
    fn patch_only_applies_editable_fields() {
        let mut config = AppConfig::default();
        let patch: ConfigPatch = serde_json::from_value(serde_json::json!({
            "theme": "dark",
            "relayPort": 2000,
            "cookies": [{"name": "SESSDATA", "value": "secret"}],
            "roomToken": "token",
            "streams": [{"type": "rtmp", "address": "rtmp://x", "key": "k"}],
            "isOpenLive": true,
            "uid": 99,
            "roomId": 42
        }))
        .unwrap();

        patch.apply(&mut config);

        assert_eq!(config.theme, "dark");
        assert_eq!(config.relay_port, 2000);
        assert!(config.cookies.is_empty());
        assert!(config.room_token.is_empty());
        assert!(config.streams.is_empty());
        assert!(!config.is_open_live);
        assert_eq!(config.uid, 0);
        assert_eq!(config.room_id, 0);
    }

    #[test]
    fn frontend_config_omits_secrets() {
        let config = AppConfig {
            cookies: vec![CookiePair {
                name: "SESSDATA".to_owned(),
                value: "secret".to_owned(),
            }],
            uid: 1,
            room_id: 2,
            room_token: "token".to_owned(),
            ..AppConfig::default()
        };

        let value = serde_json::to_value(FrontendConfig::from(&config)).unwrap();

        assert!(value.get("cookies").is_none());
        assert!(value.get("roomToken").is_none());
        assert_eq!(value["roomTokenReady"], true);
    }
}
