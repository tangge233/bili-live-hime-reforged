use tauri::State;

use crate::config::model::{ConfigPatch, FrontendConfig};
use crate::config::sanitize::normalize;
use crate::state::{schedule_config_event, SharedState};

#[tauri::command]
pub async fn config_get(state: State<'_, SharedState>) -> Result<FrontendConfig, String> {
    let config = state.config_snapshot().await;
    Ok(FrontendConfig::from(&config))
}

#[tauri::command]
pub async fn history_title_remove(
    title: String,
    state: State<'_, SharedState>,
) -> Result<FrontendConfig, String> {
    let state = state.inner().clone();
    let config = state
        .set_config(move |config| config.forget_title(&title))
        .await;
    Ok(FrontendConfig::from(&config))
}

#[tauri::command]
pub async fn history_area_remove(
    area_id: String,
    state: State<'_, SharedState>,
) -> Result<FrontendConfig, String> {
    let state = state.inner().clone();
    let config = state
        .set_config(move |config| config.forget_area(&area_id))
        .await;
    Ok(FrontendConfig::from(&config))
}

#[tauri::command]
pub async fn config_update(
    patch: ConfigPatch,
    state: State<'_, SharedState>,
) -> Result<FrontendConfig, String> {
    let state = state.inner().clone();
    let config = state
        .set_config_quiet(|config| {
            patch.apply(config);
            *config = normalize(config);
        })
        .await;
    schedule_config_event(&state);

    Ok(FrontendConfig::from(&config))
}
