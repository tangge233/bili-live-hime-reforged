use tauri::{AppHandle, State};

use crate::relay;
use crate::state::SharedState;

/// Reconciles the relay runner with the current config. The coordinator, not
/// the WebView, decides when OBS should start or stop a live session.
#[tauri::command]
pub async fn relay_sync(
    app: AppHandle,
    state: State<'_, relay::RelayAppState>,
    shared: State<'_, SharedState>,
) -> Result<(), String> {
    let config = shared.config_snapshot().await;
    relay::stop(state.inner()).await;

    if !config.relay_enabled {
        return Ok(());
    }

    relay::start(
        app,
        state.inner(),
        config.relay_port,
        config.relay_stream_key,
        shared.relay_signals.clone(),
    )
    .await
}

#[tauri::command]
pub async fn relay_stop(state: State<'_, relay::RelayAppState>) -> Result<(), String> {
    relay::stop(state.inner()).await;
    Ok(())
}
