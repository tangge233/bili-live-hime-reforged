use serde::Serialize;
use tauri::State;
use tauri_plugin_dialog::DialogExt;
use tokio::io::AsyncReadExt;

use crate::bilibili::room;
use crate::config::model::FrontendConfig;
use crate::state::SharedState;

const MAX_ANNOUNCEMENT_CHARS: usize = 60;
const MAX_COVER_BYTES: u64 = 8 * 1024 * 1024;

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
) -> Result<FrontendConfig, String> {
    if title.trim().is_empty() {
        return Err("标题不能为空".to_owned());
    }

    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let updated = room::update_title(&state.client, &credentials, &title)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&updated.session_cookies).await;

    let config = state
        .set_config(move |config| {
            config.room_title.clone_from(&title);
            config.remember_title(&title);
        })
        .await;
    Ok(FrontendConfig::from(&config))
}

#[tauri::command]
pub async fn live_update_area(
    area_id: String,
    state: State<'_, SharedState>,
) -> Result<FrontendConfig, String> {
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

    let config = state
        .set_config(move |config| {
            config.area_id.clone_from(&area_id);
            config.remember_area(&area_id);
            if let Some(parent_id) = parent_id {
                config.category_id = parent_id;
            }
        })
        .await;
    Ok(FrontendConfig::from(&config))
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
    state: State<'_, SharedState>,
) -> Result<Option<CoverUpdateResult>, String> {
    let state = state.inner().clone();
    let config = state.config_snapshot().await;
    if config.room_id == 0 {
        return Err("请先登录".to_owned());
    }

    let (sender, receiver) = tokio::sync::oneshot::channel();
    state
        .app
        .dialog()
        .file()
        .add_filter("图片", &["jpg", "jpeg", "png", "webp"])
        .pick_file(move |path| {
            let _ = sender.send(path);
        });

    let Some(path) = receiver.await.map_err(|_| "封面选择已取消".to_owned())? else {
        return Ok(None);
    };
    let path = path
        .into_path()
        .map_err(|_| "无法读取封面文件".to_owned())?;

    let file = tokio::fs::File::open(&path)
        .await
        .map_err(|_| "无法读取封面文件".to_owned())?;
    let metadata = file
        .metadata()
        .await
        .map_err(|_| "无法读取封面文件".to_owned())?;
    if !metadata.is_file() {
        return Err("封面路径不是文件".to_owned());
    }
    if metadata.len() == 0 {
        return Err("封面图片为空".to_owned());
    }
    if metadata.len() > MAX_COVER_BYTES {
        return Err("封面图片过大".to_owned());
    }

    // Read through a bounded reader so a file that grows after the metadata
    // check cannot force an unbounded allocation.
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_COVER_BYTES + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| "无法读取封面文件".to_owned())?;
    if bytes.is_empty() {
        return Err("封面图片为空".to_owned());
    }
    if bytes.len() as u64 > MAX_COVER_BYTES {
        return Err("封面图片过大".to_owned());
    }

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

    Ok(Some(CoverUpdateResult { cover }))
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
