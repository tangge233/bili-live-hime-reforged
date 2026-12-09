use std::time::Duration;

use serde::Serialize;
use tauri::Emitter;
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::commands::live;
use crate::models::Stream;
use crate::relay::{self, RelayAppState, RelaySignal, RelayStreamKind};
use crate::state::SharedState;

const AUTO_STOP_DELAY: Duration = Duration::from_secs(8);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RelayNotice {
    level: &'static str,
    title: String,
    description: String,
}

fn notice(state: &SharedState, level: &'static str, title: &str, description: &str) {
    let _ = state.app.emit(
        "relay-notice",
        RelayNotice {
            level,
            title: title.to_owned(),
            description: description.to_owned(),
        },
    );
}

struct Controller {
    state: SharedState,
    relay_state: RelayAppState,
    started_by_relay: bool,
    handled_session: u64,
}

impl Controller {
    async fn bind_target(&self, session: u64, stream: &Stream) -> bool {
        match relay::set_target(&self.relay_state, session, stream.full_url()).await {
            Ok(()) => true,
            Err(error) => {
                notice(&self.state, "error", "设置转发地址失败", &error);
                let _ = relay::abort(&self.relay_state, session).await;
                false
            }
        }
    }

    async fn on_started(&mut self, session: u64) {
        // A fresh relay runner numbers sessions from 1 again.
        if session == 1 {
            self.handled_session = 0;
        }
        if session <= self.handled_session {
            return;
        }
        self.handled_session = session;

        let config = self.state.config_snapshot().await;
        if !config.is_open_live {
            self.started_by_relay = false;
        }

        {
            let runtime = self.state.live.lock().await;
            if runtime.starting || runtime.stopping {
                notice(
                    &self.state,
                    "warning",
                    "暂无法自动开播",
                    "直播状态正在切换，请稍后重新推流",
                );
                let _ = relay::abort(&self.relay_state, session).await;
                return;
            }
        }

        if !config.relay_auto_start_live {
            if let Some(stream) = config.streams.first() {
                self.bind_target(session, stream).await;
                return;
            }
            notice(
                &self.state,
                "warning",
                "检测到 OBS 推流",
                "自动开播已关闭，请先手动开始直播",
            );
            let _ = relay::abort(&self.relay_state, session).await;
            return;
        }

        if config.is_open_live {
            if let Some(stream) = config.streams.first() {
                if !self.bind_target(session, stream).await && self.started_by_relay {
                    self.started_by_relay = false;
                    let _ = live::stop_live(&self.state).await;
                }
                return;
            }
            notice(
                &self.state,
                "error",
                "检测到 OBS 推流",
                "当前直播没有可用推流地址，请重新开播",
            );
            let _ = relay::abort(&self.relay_state, session).await;
            return;
        }

        match live::start_live(&self.state).await {
            Ok(result) if result.status == "started" => {
                self.started_by_relay = true;
                let Some(stream) = result.config.streams.first() else {
                    notice(&self.state, "error", "自动开播失败", "开播响应没有推流地址");
                    self.started_by_relay = false;
                    let _ = live::stop_live(&self.state).await;
                    return;
                };
                if !self.bind_target(session, stream).await {
                    self.started_by_relay = false;
                    let _ = live::stop_live(&self.state).await;
                }
            }
            Ok(_) => {
                notice(
                    &self.state,
                    "error",
                    "自动开播失败",
                    "请检查标题与分区，或完成扫码验证后重新推流",
                );
                let _ = relay::abort(&self.relay_state, session).await;
            }
            Err(error) => {
                notice(&self.state, "error", "自动开播失败", &error);
                let _ = relay::abort(&self.relay_state, session).await;
            }
        }
    }

    async fn on_ended(&mut self, session: u64, reason: &str) -> bool {
        if session != self.handled_session {
            return false;
        }
        if reason != "obs" && reason != "error" {
            return false;
        }
        if !self.started_by_relay {
            return false;
        }

        self.state.config_snapshot().await.relay_auto_stop_live
    }

    async fn auto_stop(&mut self, session: u64) {
        if session != self.handled_session || !self.started_by_relay {
            return;
        }

        let config = self.state.config_snapshot().await;
        if !config.is_open_live {
            self.started_by_relay = false;
            return;
        }

        self.started_by_relay = false;
        match live::stop_live(&self.state).await {
            Ok(config) if !config.is_open_live => {
                notice(&self.state, "info", "OBS 推流已结束", "已自动关闭直播");
            }
            Ok(_) => {
                notice(
                    &self.state,
                    "error",
                    "自动下播失败",
                    "请检查网络后手动停止直播",
                );
            }
            Err(error) => {
                notice(&self.state, "error", "自动下播失败", &error);
            }
        }
    }
}

pub fn spawn(
    state: SharedState,
    relay_state: RelayAppState,
    mut receiver: mpsc::UnboundedReceiver<RelaySignal>,
) {
    tauri::async_runtime::spawn(async move {
        let mut controller = Controller {
            state,
            relay_state,
            started_by_relay: false,
            handled_session: 0,
        };
        let mut pending_stop: Option<(u64, Instant)> = None;

        loop {
            tokio::select! {
                signal = receiver.recv() => {
                    let Some(signal) = signal else {
                        break;
                    };
                    match signal.event {
                        RelayStreamKind::Started => {
                            pending_stop = None;
                            controller.on_started(signal.session).await;
                        }
                        RelayStreamKind::Ended => {
                            if controller.on_ended(signal.session, &signal.reason).await {
                                pending_stop = Some((signal.session, Instant::now() + AUTO_STOP_DELAY));
                            }
                        }
                    }
                }
                _ = async {
                    match pending_stop {
                        Some((_, deadline)) => tokio::time::sleep_until(deadline).await,
                        None => std::future::pending().await,
                    }
                } => {
                    if let Some((session, _)) = pending_stop.take() {
                        controller.auto_stop(session).await;
                    }
                }
            }
        }
    });
}
