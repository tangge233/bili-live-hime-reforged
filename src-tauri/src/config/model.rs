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
    pub category_id: String,
    pub area_id: String,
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
            category_id: String::new(),
            area_id: String::new(),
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
        }
    }
}

impl AppConfig {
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

    pub fn merge_cookies(&mut self, cookies: &[CookiePair]) {
        for cookie in cookies {
            if let Some(existing) = self
                .cookies
                .iter_mut()
                .find(|existing| existing.name == cookie.name)
            {
                existing.value.clone_from(&cookie.value);
            } else {
                self.cookies.push(cookie.clone());
            }
        }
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
            ..Self::default()
        };

        *self = preserved;
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ConfigPatch {
    pub cookies: Option<Vec<CookiePair>>,
    pub area_list: Option<Vec<ParentArea>>,
    pub theme: Option<String>,
    pub uid: Option<u64>,
    pub avatar: Option<String>,
    pub username: Option<String>,
    pub room_id: Option<u64>,
    pub room_title: Option<String>,
    pub category_id: Option<String>,
    pub area_id: Option<String>,
    #[serde(rename = "img_url")]
    pub img_url: Option<String>,
    #[serde(rename = "sub_url")]
    pub sub_url: Option<String>,
    pub room_token: Option<String>,
    pub is_open_live: Option<bool>,
    pub streams: Option<Vec<Stream>>,
    pub danmaku_sync_with_live: Option<bool>,
    pub danmaku_auto_connect_on_start: Option<bool>,
    pub close_to_tray: Option<bool>,
    pub relay_enabled: Option<bool>,
    pub relay_port: Option<u16>,
    pub relay_stream_key: Option<String>,
    pub relay_auto_start_live: Option<bool>,
    pub relay_auto_stop_live: Option<bool>,
}

impl ConfigPatch {
    pub fn apply(self, config: &mut AppConfig) {
        if let Some(value) = self.cookies {
            config.cookies = value;
        }
        if let Some(value) = self.area_list {
            config.area_list = value;
        }
        if let Some(value) = self.theme {
            config.theme = value;
        }
        if let Some(value) = self.uid {
            config.uid = value;
        }
        if let Some(value) = self.avatar {
            config.avatar = Some(value);
        }
        if let Some(value) = self.username {
            config.username = Some(value);
        }
        if let Some(value) = self.room_id {
            config.room_id = value;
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
        if let Some(value) = self.img_url {
            config.img_url = value;
        }
        if let Some(value) = self.sub_url {
            config.sub_url = value;
        }
        if let Some(value) = self.room_token {
            config.room_token = value;
        }
        if let Some(value) = self.is_open_live {
            config.is_open_live = value;
        }
        if let Some(value) = self.streams {
            config.streams = value;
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_cookies_by_name() {
        let mut config = AppConfig::default();
        config.merge_cookies(&[CookiePair {
            name: "SESSDATA".to_owned(),
            value: "one".to_owned(),
        }]);
        config.merge_cookies(&[CookiePair {
            name: "SESSDATA".to_owned(),
            value: "two".to_owned(),
        }]);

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
    fn patch_updates_profile_fields() {
        let mut config = AppConfig {
            avatar: Some("old".to_owned()),
            username: Some("old".to_owned()),
            ..AppConfig::default()
        };
        let patch: ConfigPatch = serde_json::from_value(serde_json::json!({
            "avatar": "new-face",
            "username": "new"
        }))
        .unwrap();

        patch.apply(&mut config);

        assert_eq!(config.avatar, Some("new-face".to_owned()));
        assert_eq!(config.username, Some("new".to_owned()));
    }
}
