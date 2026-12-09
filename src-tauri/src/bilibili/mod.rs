// The HTTP endpoints are wired into Tauri commands incrementally. Remove this
// allow once the live and room-management command layers are in place.
#![allow(dead_code)]

pub mod auth;
pub mod client;
pub mod manager;
pub mod room;
pub mod sign;
pub mod types;

pub const API_BASE: &str = "https://api.bilibili.com";
pub const LIVE_BASE: &str = "https://api.live.bilibili.com";
pub const LIVE_ORIGIN: &str = "https://live.bilibili.com";
pub const PASSPORT_BASE: &str = "https://passport.bilibili.com";

/// A snapshot of the credentials needed for one API call. The command layer
/// builds it from the shared config so API functions never touch app state.
#[derive(Debug, Clone, Default)]
pub struct Credentials {
    pub cookie: String,
    pub csrf: String,
    pub uid: u64,
    pub room_id: u64,
    pub img_key: String,
    pub sub_key: String,
}
