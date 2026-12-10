use base64::Engine as _;
use serde::Serialize;
use tauri::State;

use crate::bilibili::room;
use crate::config::model::AppConfig;
use crate::state::SharedState;

const MAX_ANNOUNCEMENT_CHARS: usize = 60;
const MAX_COVER_BYTES: usize = 8 * 1024 * 1024;
const MAX_COVER_BASE64_LENGTH: usize = (MAX_COVER_BYTES / 3 + 1) * 4 + 4;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Announcement {
    pub content: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverInfo {
    pub cover: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverUpdateResult {
    pub cover: String,
}

fn normalize_announcement(content: &str) -> Result<String, String> {
    let content = content.trim();
    if content.chars().count() > MAX_ANNOUNCEMENT_CHARS {
        return Err(format!("公告最多 {MAX_ANNOUNCEMENT_CHARS} 个字符"));
    }

    Ok(content.to_owned())
}

fn decode_cover(data: &str) -> Result<Vec<u8>, String> {
    let payload = data.split_once(',').map(|(_, rest)| rest).unwrap_or(data);
    if payload.len() > MAX_COVER_BASE64_LENGTH {
        return Err("封面图片过大".to_owned());
    }

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(payload)
        .map_err(|_| "封面数据无效".to_owned())?;
    if bytes.is_empty() {
        return Err("封面图片为空".to_owned());
    }
    if bytes.len() > MAX_COVER_BYTES {
        return Err("封面图片过大".to_owned());
    }

    Ok(bytes)
}

fn detect_image_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some("image/png");
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }

    None
}

#[tauri::command]
pub async fn live_update_title(
    title: String,
    state: State<'_, SharedState>,
) -> Result<AppConfig, String> {
    if title.trim().is_empty() {
        return Err("标题不能为空".to_owned());
    }

    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let updated = room::update_title(&state.client, &credentials, &title)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&updated.session_cookies).await;

    Ok(state
        .set_config(move |config| {
            config.room_title.clone_from(&title);
            config.remember_title(&title);
        })
        .await)
}

#[tauri::command]
pub async fn live_update_area(
    area_id: String,
    state: State<'_, SharedState>,
) -> Result<AppConfig, String> {
    if area_id.is_empty() {
        return Err("分区不能为空".to_owned());
    }

    let state = state.inner().clone();
    let config = state.config_snapshot().await;
    let parent_id = config
        .area_list
        .iter()
        .find(|parent| parent.list.iter().any(|area| area.id == area_id))
        .map(|parent| parent.id.clone());

    let credentials = state.credentials().await;
    let updated = room::update_area(&state.client, &credentials, &area_id)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&updated.session_cookies).await;

    Ok(state
        .set_config(move |config| {
            config.area_id.clone_from(&area_id);
            config.remember_area(&area_id);
            if let Some(parent_id) = parent_id {
                config.category_id = parent_id;
            }
        })
        .await)
}

#[tauri::command]
pub async fn live_announcement_get(state: State<'_, SharedState>) -> Result<Announcement, String> {
    let state = state.inner().clone();
    let config = state.config_snapshot().await;
    if config.uid == 0 {
        return Err("请先登录".to_owned());
    }

    let credentials = state.credentials().await;
    let response = room::master_info(&state.client, &credentials, config.uid)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&response.session_cookies).await;

    Ok(Announcement {
        content: response.data.room_news.content,
    })
}

#[tauri::command]
pub async fn live_announcement_update(
    content: String,
    state: State<'_, SharedState>,
) -> Result<Announcement, String> {
    let content = normalize_announcement(&content)?;
    let state = state.inner().clone();
    let config = state.config_snapshot().await;
    if config.uid == 0 || config.room_id == 0 {
        return Err("请先登录".to_owned());
    }

    let credentials = state.credentials().await;
    let response = room::update_room_news(&state.client, &credentials, &content)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&response.session_cookies).await;

    Ok(Announcement { content })
}

#[tauri::command]
pub async fn live_cover_get(state: State<'_, SharedState>) -> Result<CoverInfo, String> {
    let state = state.inner().clone();
    let config = state.config_snapshot().await;
    if config.room_id == 0 {
        return Err("请先登录".to_owned());
    }

    let credentials = state.credentials().await;
    let response = room::room_info(&state.client, &credentials, config.room_id)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&response.session_cookies).await;

    Ok(CoverInfo {
        cover: response.data.user_cover,
    })
}

#[tauri::command]
pub async fn live_cover_update(
    data: String,
    state: State<'_, SharedState>,
) -> Result<CoverUpdateResult, String> {
    let state = state.inner().clone();
    let config = state.config_snapshot().await;
    if config.room_id == 0 {
        return Err("请先登录".to_owned());
    }

    let bytes = decode_cover(&data)?;
    let mime = detect_image_mime(&bytes).ok_or_else(|| "仅支持 JPG、PNG、WebP 格式".to_owned())?;

    let credentials = state.credentials().await;
    let uploaded = room::upload_cover(&state.client, &credentials, bytes, mime)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&uploaded.session_cookies).await;

    let location = uploaded.data.location;
    if location.trim().is_empty() {
        return Err("封面上传未返回图片地址".to_owned());
    }
    let cover = room::cover_url(&location);

    // The documented endpoint is the pre-live settings API; while a room is
    // already live the request is rejected by Bilibili and surfaced as an error.
    let credentials = state.credentials().await;
    let applied = room::update_pre_live_info(&state.client, &credentials, &cover)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&applied.session_cookies).await;

    Ok(CoverUpdateResult { cover })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_announcement_length() {
        assert_eq!(normalize_announcement("  你好  ").unwrap(), "你好");
        assert!(normalize_announcement(&"好".repeat(MAX_ANNOUNCEMENT_CHARS)).is_ok());
        assert!(normalize_announcement(&"好".repeat(MAX_ANNOUNCEMENT_CHARS + 1)).is_err());
    }

    #[test]
    fn decodes_plain_and_data_url_covers() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        let encoded = base64::engine::general_purpose::STANDARD.encode(png);

        assert_eq!(decode_cover(&encoded).unwrap(), png);
        assert_eq!(
            decode_cover(&format!("data:image/png;base64,{encoded}")).unwrap(),
            png
        );
        assert!(decode_cover("not base64!!").is_err());
        assert!(decode_cover("").is_err());
    }

    #[test]
    fn detects_image_signatures() {
        assert_eq!(
            detect_image_mime(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some("image/jpeg")
        );
        assert_eq!(
            detect_image_mime(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]),
            Some("image/png")
        );
        assert_eq!(detect_image_mime(b"RIFFxxxxWEBP"), Some("image/webp"));
        assert_eq!(detect_image_mime(b"GIF89a"), None);
    }
}
