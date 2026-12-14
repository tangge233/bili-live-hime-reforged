use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use tauri::{Emitter, State};

use crate::bilibili::room;
use crate::connection::SocketClient;
use crate::state::SharedState;

const MAX_AUTH_TOKEN_BYTES: usize = 8 * 1024;
const RECONNECT_INITIAL_DELAY: Duration = Duration::from_secs(5);
const RECONNECT_MAX_DELAY: Duration = Duration::from_secs(60);
const STABLE_CONNECTION_THRESHOLD: Duration = Duration::from_secs(10);

pub async fn start_connection(
    state: &SharedState,
    uid: u64,
    room: u32,
    token: String,
) -> Result<(), String> {
    if uid == 0 {
        return Err("Invalid user id".to_string());
    }
    if room == 0 {
        return Err("Invalid room id".to_string());
    }
    if token.is_empty() || token.len() > MAX_AUTH_TOKEN_BYTES {
        return Err("Invalid danmaku token".to_string());
    }

    let mut connection = state.connection.lock().await;
    if let Some(handle) = &connection.handle {
        if !handle.is_finished() {
            return Err("Already connected".to_string());
        }
    }

    let app = state.app.clone();
    let connected = connection.connected.clone();
    let handle = tokio::spawn(async move {
        let client = SocketClient::new(app.clone());
        let mut reconnect_delay = RECONNECT_INITIAL_DELAY;

        loop {
            let _ = app.emit(
                "connection-connecting",
                serde_json::json!({ "status": "connecting" }),
            );
            let started = Instant::now();
            if let Err(error) = client
                .connection(uid, room, token.clone(), connected.clone())
                .await
            {
                eprintln!("Connection error: {error}");
            }

            connected.store(false, Ordering::Relaxed);
            let stable = started.elapsed() >= STABLE_CONNECTION_THRESHOLD;
            if stable {
                reconnect_delay = RECONNECT_INITIAL_DELAY;
            }
            tokio::time::sleep(reconnect_delay).await;
            if !stable {
                reconnect_delay = (reconnect_delay * 2).min(RECONNECT_MAX_DELAY);
            }
        }
    });

    connection.handle = Some(handle);
    Ok(())
}

pub async fn stop_connection(state: &SharedState) {
    let mut connection = state.connection.lock().await;
    if let Some(handle) = connection.handle.take() {
        handle.abort();
    }
    connection.connected.store(false, Ordering::Relaxed);
    drop(connection);

    let _ = state.app.emit(
        "connection-closed",
        serde_json::json!({ "status": "disconnected" }),
    );
}

#[tauri::command]
pub async fn comment_connect(state: State<'_, SharedState>) -> Result<String, String> {
    let state = state.inner().clone();
    let config = state.config_snapshot().await;
    if config.uid == 0 || config.room_id == 0 || config.room_token.is_empty() {
        return Err("弹幕凭证尚未就绪".to_owned());
    }
    let room = u32::try_from(config.room_id).map_err(|_| "直播间 ID 无效".to_owned())?;
    start_connection(&state, config.uid, room, config.room_token).await?;
    Ok("Connecting...".to_string())
}

#[tauri::command]
pub async fn comment_disconnect(state: State<'_, SharedState>) -> Result<String, String> {
    stop_connection(state.inner()).await;
    Ok("Disconnected".to_string())
}

#[tauri::command]
pub async fn danmaku_send(message: String, state: State<'_, SharedState>) -> Result<(), String> {
    let message = message.trim();
    if message.is_empty() {
        return Err("弹幕不能为空".to_owned());
    }

    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let response = room::send_comment(&state.client, &credentials, message)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&response.session_cookies).await;

    Ok(())
}

#[tauri::command]
pub async fn comment_is_connected(state: State<'_, SharedState>) -> Result<bool, String> {
    Ok(state
        .connection
        .lock()
        .await
        .connected
        .load(Ordering::Relaxed))
}
