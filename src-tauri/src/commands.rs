use tauri::{AppHandle, Emitter};

use crate::{connection::SocketClient, relay, storage, AppState};

const MAX_AUTH_TOKEN_BYTES: usize = 8 * 1024;

fn ensure_payload_within_limit(contents: &str) -> Result<(), String> {
    if contents.len() > storage::MAX_CONFIG_BYTES {
        return Err(format!(
            "payload exceeds the {} byte limit",
            storage::MAX_CONFIG_BYTES
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn comment_connect(
    uid: u64,
    room: u32,
    token: String,
    app_handle: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    if uid == 0 {
        return Err("Invalid user id".to_string());
    }
    if room == 0 {
        return Err("Invalid room id".to_string());
    }
    if token.is_empty() || token.len() > MAX_AUTH_TOKEN_BYTES {
        return Err("Invalid danmaku token".to_string());
    }

    let mut conn_state = state.lock().await;
    if let Some(handle) = &conn_state.handle {
        if !handle.is_finished() {
            return Err("Already connected".to_string());
        }
    }

    let handle = tokio::spawn(async move {
        let client = SocketClient::new(app_handle);
        if let Err(e) = client.connection(uid, room, token).await {
            eprintln!("Connection error: {}", e);
        }
    });

    conn_state.handle = Some(handle);

    Ok("Connecting...".to_string())
}

#[tauri::command]
pub async fn comment_disconnect(
    app_handle: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let mut conn_state = state.lock().await;

    if let Some(handle) = conn_state.handle.take() {
        handle.abort();
    }

    // Let every window (main and floating comments) clear its local state.
    let _ = app_handle.emit(
        "connection-closed",
        serde_json::json!({ "status": "disconnected" }),
    );

    Ok("Disconnected".to_string())
}

#[tauri::command]
pub async fn comment_is_connected(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let conn_state = state.lock().await;

    Ok(match &conn_state.handle {
        Some(handle) => !handle.is_finished(),
        None => false,
    })
}

#[tauri::command]
pub async fn relay_start(
    app: AppHandle,
    state: tauri::State<'_, relay::RelayAppState>,
    port: u16,
    key: String,
) -> Result<(), String> {
    relay::start(app, state.inner(), port, key).await
}

#[tauri::command]
pub async fn relay_stop(state: tauri::State<'_, relay::RelayAppState>) -> Result<(), String> {
    relay::stop(state.inner()).await;
    Ok(())
}

#[tauri::command]
pub async fn relay_set_target(
    state: tauri::State<'_, relay::RelayAppState>,
    session: u64,
    url: String,
) -> Result<(), String> {
    relay::set_target(state.inner(), session, url).await
}

#[tauri::command]
pub async fn relay_abort(
    state: tauri::State<'_, relay::RelayAppState>,
    session: u64,
) -> Result<(), String> {
    relay::abort(state.inner(), session).await
}

#[tauri::command]
pub async fn load_app_config(app: AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || storage::load_config(&app))
        .await
        .map_err(|e| format!("config load task failed: {e}"))?
}

#[tauri::command]
pub async fn save_app_config(app: AppHandle, contents: String) -> Result<(), String> {
    ensure_payload_within_limit(&contents)?;

    tauri::async_runtime::spawn_blocking(move || storage::save_config(&app, &contents))
        .await
        .map_err(|e| format!("config save task failed: {e}"))?
}

#[tauri::command]
pub async fn load_app_secrets(app: AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || storage::load_secrets(&app))
        .await
        .map_err(|e| format!("secret load task failed: {e}"))?
}

#[tauri::command]
pub async fn save_app_secrets(app: AppHandle, contents: String) -> Result<(), String> {
    ensure_payload_within_limit(&contents)?;

    tauri::async_runtime::spawn_blocking(move || storage::save_secrets(&app, &contents))
        .await
        .map_err(|e| format!("secret save task failed: {e}"))?
}

#[tauri::command]
pub async fn clear_app_secrets(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || storage::clear_secrets(&app))
        .await
        .map_err(|e| format!("secret clear task failed: {e}"))?
}
