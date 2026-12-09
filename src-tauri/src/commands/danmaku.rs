use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{Emitter, State};

use crate::bilibili::room;
use crate::connection::SocketClient;
use crate::state::SharedState;

const MAX_AUTH_TOKEN_BYTES: usize = 8 * 1024;
const RECONNECT_DELAY: Duration = Duration::from_secs(5);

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
        loop {
            let _ = app.emit(
                "connection-connecting",
                serde_json::json!({ "status": "connecting" }),
            );
            let client = SocketClient::new(app.clone());
            if let Err(error) = client
                .connection(uid, room, token.clone(), connected.clone())
                .await
            {
                eprintln!("Connection error: {error}");
            }

            connected.store(false, Ordering::Relaxed);
            tokio::time::sleep(RECONNECT_DELAY).await;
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
pub async fn comment_connect(
    uid: u64,
    room: u32,
    token: String,
    state: State<'_, SharedState>,
) -> Result<String, String> {
    start_connection(state.inner(), uid, room, token).await?;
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
