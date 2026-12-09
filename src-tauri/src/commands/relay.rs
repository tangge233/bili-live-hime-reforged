use tauri::{AppHandle, State};

use crate::relay;

#[tauri::command]
pub async fn relay_start(
    app: AppHandle,
    state: State<'_, relay::RelayAppState>,
    port: u16,
    key: String,
) -> Result<(), String> {
    relay::start(app, state.inner(), port, key).await
}

#[tauri::command]
pub async fn relay_stop(state: State<'_, relay::RelayAppState>) -> Result<(), String> {
    relay::stop(state.inner()).await;
    Ok(())
}

#[tauri::command]
pub async fn relay_set_target(
    state: State<'_, relay::RelayAppState>,
    session: u64,
    url: String,
) -> Result<(), String> {
    relay::set_target(state.inner(), session, url).await
}

#[tauri::command]
pub async fn relay_abort(
    state: State<'_, relay::RelayAppState>,
    session: u64,
) -> Result<(), String> {
    relay::abort(state.inner(), session).await
}
