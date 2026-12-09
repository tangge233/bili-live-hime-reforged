use tauri::State;

use crate::config::model::{AppConfig, ConfigPatch};
use crate::state::SharedState;

#[tauri::command]
pub async fn config_get(state: State<'_, SharedState>) -> Result<AppConfig, String> {
    Ok(state.config_snapshot().await)
}

#[tauri::command]
pub async fn config_update(
    patch: ConfigPatch,
    state: State<'_, SharedState>,
) -> Result<AppConfig, String> {
    Ok(state.inner().set_config(|config| patch.apply(config)).await)
}
