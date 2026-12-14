use serde::Serialize;
use tauri::State;

use crate::bilibili::client::{ApiError, ApiResponse};
use crate::bilibili::manager;
use crate::bilibili::types::{
    AdminDto, ContributionRankItemDto, KeywordListDto, RoomSilentDto, SearchUserDto, SilentUserDto,
};
use crate::state::SharedState;

fn validate_uid(uid: &str) -> Result<(), String> {
    if uid.is_empty() || !uid.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("UID 必须为数字".to_owned());
    }
    Ok(())
}

async fn apply<T>(
    state: &SharedState,
    response: Result<ApiResponse<T>, ApiError>,
) -> Result<T, String> {
    let response = response.map_err(|error| error.to_string())?;
    state.apply_session_cookies(&response.session_cookies).await;
    Ok(response.data)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminListResult {
    pub items: Vec<AdminDto>,
    pub max_room_anchors_number: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SilentUserListResult {
    pub items: Vec<SilentUserDto>,
    pub total: u64,
}

#[tauri::command]
pub async fn manager_admins_list(state: State<'_, SharedState>) -> Result<AdminListResult, String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let result = manager::admins_all(&state.client, &credentials)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&result.session_cookies).await;

    Ok(AdminListResult {
        items: result.items,
        max_room_anchors_number: result.max_room_anchors_number,
    })
}

#[tauri::command]
pub async fn manager_admin_add(uid: String, state: State<'_, SharedState>) -> Result<(), String> {
    validate_uid(&uid)?;
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::add_admin(&state.client, &credentials, &uid).await,
    )
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn manager_admin_remove(
    uid: String,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    validate_uid(&uid)?;
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::delete_admin(&state.client, &credentials, &uid).await,
    )
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn manager_silent_list(
    state: State<'_, SharedState>,
) -> Result<SilentUserListResult, String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let result = manager::silent_users_all(&state.client, &credentials)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&result.session_cookies).await;

    Ok(SilentUserListResult {
        items: result.items,
        total: result.total,
    })
}

#[tauri::command]
pub async fn manager_silent_search(
    keyword: String,
    state: State<'_, SharedState>,
) -> Result<Vec<SearchUserDto>, String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let result = apply(
        &state,
        manager::search_users(&state.client, &credentials, &keyword).await,
    )
    .await?;
    Ok(result.items)
}

#[tauri::command]
pub async fn manager_silent_add(
    uid: String,
    hour: String,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    validate_uid(&uid)?;
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::add_silent_user(&state.client, &credentials, &uid, &hour).await,
    )
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn manager_silent_remove(
    uid: String,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    validate_uid(&uid)?;
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::delete_silent_user(&state.client, &credentials, &uid).await,
    )
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn manager_room_silent_get(
    state: State<'_, SharedState>,
) -> Result<RoomSilentDto, String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::room_silent(&state.client, &credentials).await,
    )
    .await
}

#[tauri::command]
pub async fn manager_room_silent_set(
    kind: String,
    level: u64,
    minute: u64,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::set_room_silent(&state.client, &credentials, &kind, level, minute).await,
    )
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn manager_blocked_words(
    state: State<'_, SharedState>,
) -> Result<KeywordListDto, String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::blocked_words(&state.client, &credentials).await,
    )
    .await
}

#[tauri::command]
pub async fn manager_blocked_word_add(
    keyword: String,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::add_blocked_word(&state.client, &credentials, &keyword).await,
    )
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn manager_blocked_word_remove(
    keyword: String,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    apply(
        &state,
        manager::delete_blocked_word(&state.client, &credentials, &keyword).await,
    )
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn manager_contribution_rank(
    state: State<'_, SharedState>,
) -> Result<Vec<ContributionRankItemDto>, String> {
    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let result = apply(
        &state,
        manager::contribution_rank(&state.client, &credentials).await,
    )
    .await?;
    Ok(result.item.unwrap_or_default())
}
