use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{Emitter, State};
use tokio::time::MissedTickBehavior;

use crate::bilibili::room;
use crate::bilibili::types::{StartLiveData, StartLiveResponse};
use crate::config::model::AppConfig;
use crate::models::{sort_streams, Stream};
use crate::state::SharedState;

use super::danmaku;

const POLL_INTERVAL: Duration = Duration::from_secs(60);
const LOCAL_CHANGE_GRACE: Duration = Duration::from_secs(30);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStateEvent {
    pub starting: bool,
    pub stopping: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStatusEvent {
    pub is_live: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStartResult {
    pub status: &'static str,
    pub qr_url: Option<String>,
    pub config: AppConfig,
}

async fn emit_live_state(state: &SharedState) {
    let runtime = state.live.lock().await;
    let _ = state.app.emit(
        "live-state-changed",
        LiveStateEvent {
            starting: runtime.starting,
            stopping: runtime.stopping,
        },
    );
}

fn build_streams(data: Option<StartLiveData>) -> Result<Vec<Stream>, String> {
    let data = data.ok_or_else(|| "开播响应缺少推流信息".to_owned())?;
    let mut streams = Vec::new();

    if let Some(rtmp) = data.rtmp {
        if !rtmp.addr.is_empty() && !rtmp.code.is_empty() {
            streams.push(Stream {
                kind: "rtmp-1".to_owned(),
                address: rtmp.addr,
                key: rtmp.code,
            });
        }
    }

    let mut rtmp_index = 1;
    let mut srt_index = 0;
    for protocol in data.protocols {
        if protocol.addr.is_empty() || protocol.code.is_empty() {
            continue;
        }
        match protocol.protocol.as_str() {
            "rtmp" => {
                rtmp_index += 1;
                streams.push(Stream {
                    kind: format!("rtmp-{rtmp_index}"),
                    address: protocol.addr,
                    key: protocol.code,
                });
            }
            "srt" => {
                srt_index += 1;
                streams.push(Stream {
                    kind: format!("srt-{srt_index}"),
                    address: protocol.addr,
                    key: protocol.code,
                });
            }
            _ => {}
        }
    }

    Ok(sort_streams(streams))
}

async fn start_live_inner(state: &SharedState) -> Result<LiveStartResult, String> {
    let config = state.config_snapshot().await;
    if config.is_open_live {
        return Err("直播已开始".to_owned());
    }
    if config.room_title.trim().is_empty()
        || config.category_id.is_empty()
        || config.area_id.is_empty()
    {
        return Err("请先在开播设置中填写标题与分区".to_owned());
    }

    let credentials = state.credentials().await;
    let version = room::live_version(&state.client, &credentials)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&version.session_cookies).await;

    let title = config.room_title.clone();
    let updated = room::update_title(&state.client, &credentials, &title)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&updated.session_cookies).await;

    let version = version.data;
    let started = room::start_live(
        &state.client,
        &credentials,
        &version.curr_version,
        &version.build.to_string(),
        &config.area_id,
    )
    .await
    .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&started.session_cookies).await;

    let StartLiveResponse {
        code,
        message,
        data,
    } = started.data;
    match code {
        0 => {}
        60024 => {
            let qr_url = data.and_then(|data| (!data.qr.is_empty()).then_some(data.qr));
            let config = state.config_snapshot().await;
            return Ok(LiveStartResult {
                status: "verificationRequired",
                qr_url,
                config,
            });
        }
        60043 => {
            let qr_url = format!(
                "https://www.bilibili.com/blackboard/live/face-auth-middle.html?source_event=400&mid={}",
                config.uid
            );
            let config = state.config_snapshot().await;
            return Ok(LiveStartResult {
                status: "faceAuthRequired",
                qr_url: Some(qr_url),
                config,
            });
        }
        code => {
            let reason = if message.is_empty() {
                code.to_string()
            } else {
                message
            };
            return Err(format!("开始直播失败：{reason}"));
        }
    }

    let streams = build_streams(data)?;
    let config = state
        .set_config(move |config| {
            config.is_open_live = true;
            config.streams = streams;
        })
        .await;

    if config.danmaku_sync_with_live
        && config.uid != 0
        && config.room_id != 0
        && !config.room_token.is_empty()
    {
        if let Err(error) = danmaku::start_connection(
            state,
            config.uid,
            config.room_id as u32,
            config.room_token.clone(),
        )
        .await
        {
            if error != "Already connected" {
                eprintln!("Failed to connect danmaku after live start: {error}");
            }
        }
    }

    Ok(LiveStartResult {
        status: "started",
        qr_url: None,
        config,
    })
}

pub async fn start_live(state: &SharedState) -> Result<LiveStartResult, String> {
    {
        let mut runtime = state.live.lock().await;
        if runtime.starting {
            return Err("正在开播，请稍候".to_owned());
        }
        runtime.starting = true;
    }
    emit_live_state(state).await;

    let result = start_live_inner(state).await;

    {
        let mut runtime = state.live.lock().await;
        runtime.starting = false;
        runtime.last_change = Instant::now();
    }
    emit_live_state(state).await;

    result
}

#[tauri::command]
pub async fn live_start(state: State<'_, SharedState>) -> Result<LiveStartResult, String> {
    start_live(state.inner()).await
}

pub async fn stop_live(state: &SharedState) -> Result<AppConfig, String> {
    let config = state.config_snapshot().await;
    if !config.is_open_live {
        return Ok(config);
    }

    {
        let mut runtime = state.live.lock().await;
        if runtime.stopping {
            return Err("正在停止直播".to_owned());
        }
        runtime.stopping = true;
    }
    emit_live_state(state).await;

    let result = async {
        let credentials = state.credentials().await;
        let stopped = room::stop_live(&state.client, &credentials)
            .await
            .map_err(|error| error.to_string())?;
        state.apply_session_cookies(&stopped.session_cookies).await;

        let config = state
            .set_config(|config| {
                config.is_open_live = false;
                config.streams.clear();
            })
            .await;

        if config.danmaku_sync_with_live {
            danmaku::stop_connection(state).await;
            let _ = state.app.emit(
                "connection-closed",
                serde_json::json!({ "status": "disconnected" }),
            );
        }

        Ok::<AppConfig, String>(config)
    }
    .await;

    {
        let mut runtime = state.live.lock().await;
        runtime.stopping = false;
        runtime.last_change = Instant::now();
    }
    emit_live_state(state).await;

    result
}

#[tauri::command]
pub async fn live_stop(state: State<'_, SharedState>) -> Result<AppConfig, String> {
    stop_live(state.inner()).await
}

#[tauri::command]
pub async fn live_update_title(
    title: String,
    state: State<'_, SharedState>,
) -> Result<AppConfig, String> {
    if title.trim().is_empty() {
        return Err("标题不能为空".to_owned());
    }

    let state = state.inner().clone();
    let credentials = state.credentials().await;
    let updated = room::update_title(&state.client, &credentials, &title)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&updated.session_cookies).await;

    Ok(state
        .set_config(move |config| config.room_title = title)
        .await)
}

#[tauri::command]
pub async fn live_update_area(
    area_id: String,
    state: State<'_, SharedState>,
) -> Result<AppConfig, String> {
    if area_id.is_empty() {
        return Err("分区不能为空".to_owned());
    }

    let state = state.inner().clone();
    let config = state.config_snapshot().await;
    let parent_id = config
        .area_list
        .iter()
        .find(|parent| parent.list.iter().any(|area| area.id == area_id))
        .map(|parent| parent.id.clone());

    let credentials = state.credentials().await;
    let updated = room::update_area(&state.client, &credentials, &area_id)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&updated.session_cookies).await;

    Ok(state
        .set_config(move |config| {
            config.area_id = area_id;
            if let Some(parent_id) = parent_id {
                config.category_id = parent_id;
            }
        })
        .await)
}

async fn poll_once(state: &SharedState) -> Result<(), String> {
    let config = state.config_snapshot().await;
    if !config.is_authenticated() || config.room_id == 0 {
        return Ok(());
    }

    {
        let runtime = state.live.lock().await;
        if runtime.starting
            || runtime.stopping
            || runtime.last_change.elapsed() < LOCAL_CHANGE_GRACE
        {
            return Ok(());
        }
    }

    let credentials = state.credentials().await;
    let response = room::room_info(&state.client, &credentials, config.room_id)
        .await
        .map_err(|error| error.to_string())?;
    state.apply_session_cookies(&response.session_cookies).await;

    let info = response.data;
    let is_live = info.live_status == 1;
    if is_live == config.is_open_live {
        return Ok(());
    }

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

    let _ = state
        .app
        .emit("live-status-changed", LiveStatusEvent { is_live });
    Ok(())
}

pub fn spawn_poller(state: SharedState) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(POLL_INTERVAL);
        interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
        interval.tick().await;

        loop {
            interval.tick().await;
            if let Err(error) = poll_once(&state).await {
                eprintln!("Live status poll failed: {error}");
            }
        }
    });
}
