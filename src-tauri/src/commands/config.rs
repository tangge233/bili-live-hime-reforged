use tauri::State;

use crate::config::model::{AppConfig, ConfigPatch};
use crate::config::sanitize::normalize;
use crate::state::{schedule_config_event, SharedState};

#[tauri::command]
pub async fn config_get(state: State<'_, SharedState>) -> Result<AppConfig, String> {
    Ok(state.config_snapshot().await)
}

#[tauri::command]
pub async fn history_title_remove(
    title: String,
    state: State<'_, SharedState>,
) -> Result<AppConfig, String> {
    let state = state.inner().clone();
    Ok(state
        .set_config(move |config| config.forget_title(&title))
        .await)
}

#[tauri::command]
pub async fn history_area_remove(
    area_id: String,
    state: State<'_, SharedState>,
) -> Result<AppConfig, String> {
    let state = state.inner().clone();
    Ok(state
        .set_config(move |config| config.forget_area(&area_id))
        .await)
}

#[tauri::command]
pub async fn config_update(
    patch: ConfigPatch,
    state: State<'_, SharedState>,
) -> Result<AppConfig, String> {
    let state = state.inner().clone();
    let config = state
        .set_config_quiet(|config| {
            patch.apply(config);
            *config = normalize(config);
        })
        .await;
    schedule_config_event(&state);

    Ok(config)
}
