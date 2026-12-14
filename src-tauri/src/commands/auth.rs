use std::time::Duration;

use serde::Serialize;
use tauri::{Emitter, State};

use crate::bilibili::client::ApiError;
use crate::bilibili::{auth, room};
use crate::config::model::{AppConfig, FrontendConfig};
use crate::config::sanitize::parse_cookie_header;
use crate::config::store;
use crate::state::SharedState;

use super::{danmaku, live};

const QR_CALLBACK_LIFETIME: Duration = Duration::from_secs(180);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QrStartResponse {
    pub url: String,
}

#[derive(Clone, Serialize)]
struct QrStatusEvent {
    status: &'static str,
}

fn emit_qr_status(app: &tauri::AppHandle, status: &'static str) {
    let _ = app.emit("auth-qr-status", QrStatusEvent { status });
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapError {
    pub message: String,
    pub auth_invalid: bool,
}

impl BootstrapError {
    fn api(error: ApiError) -> Self {
        Self {
            message: error.to_string(),
            auth_invalid: error.is_auth_invalid(),
        }
    }

    fn local(message: impl Into<String>, auth_invalid: bool) -> Self {
        Self {
            message: message.into(),
            auth_invalid,
        }
    }
}

fn extract_wbi_key(url: &str) -> String {
    let file = url.rsplit('/').next().unwrap_or(url);
    file.split('.').next().unwrap_or(file).to_owned()
}

async fn clear_session(state: &SharedState) -> Result<AppConfig, String> {
    danmaku::stop_connection(state).await;

    let config = state.set_config(|config| config.clear_auth()).await;
    store::save(&state.app, &config)?;
    store::clear_secrets(&state.app)?;

    // The floating window owns a separate store and keeps its own connection.
    let _ = state.app.emit("auth-cleared", ());
    Ok(config)
}

async fn bootstrap_inner(state: &SharedState) -> Result<AppConfig, BootstrapError> {
    let config = state.config_snapshot().await;
    if !config.is_authenticated() {
        return Err(BootstrapError::local("未登录或登录信息不完整", true));
    }

    let credentials = state.credentials().await;
    let user = auth::user_info(&state.client, &credentials)
        .await
        .map_err(BootstrapError::api)?;
    state.apply_session_cookies(&user.session_cookies).await;

    let user = user.data;
    if user.mid == 0 {
        return Err(BootstrapError::local("登录状态已失效，请重新登录", true));
    }

    let uid = user.mid;
    let uname = user.uname;
    let face = user.face;
    let img_key = extract_wbi_key(&user.wbi_img.img_url);
    let sub_key = extract_wbi_key(&user.wbi_img.sub_url);

    state
        .set_config(move |config| {
            config.uid = uid;
            if !uname.is_empty() {
                config.username = Some(uname);
            }
            if !face.is_empty() {
                config.avatar = Some(face);
            }
            config.img_url = img_key;
            config.sub_url = sub_key;
        })
        .await;

    let credentials = state.credentials().await;
    let room_id = room::room_id_by_uid(&state.client, &credentials, uid)
        .await
        .map_err(BootstrapError::api)?;
    state.apply_session_cookies(&room_id.session_cookies).await;

    let room_id = room_id.data.room_id;
    if room_id == 0 {
        return Err(BootstrapError::local("未找到对应的直播间", false));
    }
    state.set_config(|config| config.room_id = room_id).await;

    let info = room::room_info(&state.client, &credentials, room_id)
        .await
        .map_err(BootstrapError::api)?;
    state.apply_session_cookies(&info.session_cookies).await;

    let info = info.data;
    let is_live = info.live_status == 1;
    let title = info.title;
    let category_id = info.parent_area_id.0;
    let area_id = info.area_id.0;

    state
        .set_config(move |config| {
            config.is_open_live = is_live;
            if !title.is_empty() {
                config.room_title = title;
            }
            if !category_id.is_empty() {
                config.category_id = category_id;
            }
            if !area_id.is_empty() {
                config.area_id = area_id;
            }
            if !is_live {
                config.streams.clear();
            }
        })
        .await;

    let areas = room::area_list(&state.client, &credentials)
        .await
        .map_err(BootstrapError::api)?;
    state.apply_session_cookies(&areas.session_cookies).await;
    let areas = areas.data;
    state
        .set_config(move |config| config.area_list = areas)
        .await;

    let token = room::room_token(&state.client, &credentials, room_id)
        .await
        .map_err(BootstrapError::api)?;
    state.apply_session_cookies(&token.session_cookies).await;
    let token = token.data.token;
    let config = state
        .set_config(move |config| config.room_token = token)
        .await;

    if config.danmaku_auto_connect_on_start
        && config.uid != 0
        && config.room_id != 0
        && !config.room_token.is_empty()
    {
        let uid = config.uid;
        let room = config.room_id as u32;
        let token = config.room_token.clone();
        if let Err(error) = danmaku::start_connection(state, uid, room, token).await {
            if error != "Already connected" {
                eprintln!("Failed to auto connect danmaku: {error}");
            }
        }
    }

    Ok(config)
}

#[tauri::command]
pub async fn bootstrap(state: State<'_, SharedState>) -> Result<FrontendConfig, BootstrapError> {
    let state = state.inner().clone();

    match bootstrap_inner(&state).await {
        Ok(config) => Ok(FrontendConfig::from(&config)),
        Err(error) => {
            // Only wipe stored credentials when Bilibili explicitly rejected
            // the session. Transient network/service failures must keep them
            // so the UI can retry without another login.
            if error.auth_invalid {
                if let Err(clear_error) = clear_session(&state).await {
                    eprintln!("Failed to clear invalid session: {clear_error}");
                }
            }
            Err(error)
        }
    }
}

#[tauri::command]
pub async fn auth_login_cookie(
    raw: String,
    state: State<'_, SharedState>,
) -> Result<FrontendConfig, String> {
    let cookies = parse_cookie_header(&raw);
    let has_session = cookies.iter().any(|cookie| cookie.name == "SESSDATA");
    let has_csrf = cookies.iter().any(|cookie| cookie.name == "bili_jct");
    if !has_session || !has_csrf {
        return Err("Cookie 无效。请检查并重试。".to_owned());
    }

    let config = state
        .inner()
        .set_config(move |config| config.cookies = cookies)
        .await;
    Ok(FrontendConfig::from(&config))
}

#[tauri::command]
pub async fn auth_qr_start(state: State<'_, SharedState>) -> Result<QrStartResponse, String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let response = auth::generate_qr(&state.client, &credentials)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&response.session_cookies).await;

    let url = response.data.url;
    let key = response.data.qrcode_key;
    if url.is_empty() || key.is_empty() {
        return Err("二维码生成失败".to_owned());
    }

    let mut qr = state.qr.lock().await;
    qr.generation = qr.generation.wrapping_add(1);
    let generation = qr.generation;
    if let Some(handle) = qr.handle.take() {
        handle.abort();
    }

    let app = state.app.clone();
    let task_state = state.clone();
    qr.handle = Some(tokio::spawn(async move {
        poll_qr_until_done(app, task_state, key, generation).await;
    }));

    Ok(QrStartResponse { url })
}

async fn poll_qr_until_done(
    app: tauri::AppHandle,
    state: SharedState,
    qrcode_key: String,
    generation: u64,
) {
    let deadline = tokio::time::Instant::now() + QR_CALLBACK_LIFETIME;
    let mut last_status = "";

    loop {
        if tokio::time::Instant::now() >= deadline {
            if state.qr.lock().await.generation == generation {
                emit_qr_status(&app, "expired");
            }
            return;
        }

        tokio::time::sleep(Duration::from_secs(1)).await;

        let credentials = state.credentials().await;
        let Ok(response) = auth::poll_qr(&state.client, &credentials, &qrcode_key).await else {
            continue;
        };

        {
            let qr = state.qr.lock().await;
            if qr.generation != generation {
                return;
            }
        }
        state.apply_session_cookies(&response.session_cookies).await;

        let status = match response.data.code {
            0 => "confirmed",
            86038 => "expired",
            86090 => "scanned",
            _ => "pending",
        };
        if status != last_status {
            emit_qr_status(&app, status);
            last_status = status;
        }
        if status == "confirmed" || status == "expired" {
            return;
        }
    }
}

#[tauri::command]
pub async fn auth_qr_cancel(state: State<'_, SharedState>) -> Result<(), String> {
    let mut qr = state.qr.lock().await;
    qr.generation = qr.generation.wrapping_add(1);
    if let Some(handle) = qr.handle.take() {
        handle.abort();
    }
    Ok(())
}

#[tauri::command]
pub async fn auth_logout(
    state: State<'_, SharedState>,
    relay_state: State<'_, crate::relay::RelayAppState>,
) -> Result<FrontendConfig, String> {
    let state = state.inner().clone();

    // Stopping the live stream is part of logging out: if it fails, keep the
    // credentials so the user can retry instead of losing the stream key.
    if state.config_snapshot().await.is_open_live {
        live::stop_live(&state).await?;
    }
    crate::relay::stop(relay_state.inner()).await;

    let config = clear_session(&state).await?;
    Ok(FrontendConfig::from(&config))
}
