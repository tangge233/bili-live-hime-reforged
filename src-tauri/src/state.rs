use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, Mutex};
use tokio::task::JoinHandle;

use crate::bilibili::client::BiliClient;
use crate::bilibili::Credentials;
use crate::config::model::{AppConfig, FrontendConfig};
use crate::config::store::ConfigWriter;
use crate::models::CookiePair;
use crate::relay::RelaySignal;

pub struct ConnectionState {
    pub handle: Option<JoinHandle<()>>,
    pub connected: Arc<AtomicBool>,
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self {
            handle: None,
            connected: Arc::new(AtomicBool::new(false)),
        }
    }
}

pub struct LiveRuntime {
    pub starting: bool,
    pub stopping: bool,
    pub last_change: Instant,
}

impl Default for LiveRuntime {
    fn default() -> Self {
        Self {
            starting: false,
            stopping: false,
            last_change: Instant::now(),
        }
    }
}

#[derive(Default)]
pub struct QrRuntime {
    pub handle: Option<JoinHandle<()>>,
    // Guards against a cancelled task applying stale scan results.
    pub generation: u64,
}

pub struct AppState {
    pub app: AppHandle,
    pub client: BiliClient,
    pub config: Mutex<AppConfig>,
    pub close_to_tray: AtomicBool,
    pub writer: ConfigWriter,
    pub connection: Mutex<ConnectionState>,
    pub live: Mutex<LiveRuntime>,
    pub qr: Mutex<QrRuntime>,
    pub relay_signals: tokio::sync::mpsc::UnboundedSender<RelaySignal>,
    /// High-frequency config edits are coalesced by a single broadcast worker.
    config_events: mpsc::UnboundedSender<()>,
}

pub type SharedState = Arc<AppState>;

impl AppState {
    pub fn new(
        app: AppHandle,
        config: AppConfig,
        writer: ConfigWriter,
        relay_signals: tokio::sync::mpsc::UnboundedSender<RelaySignal>,
        config_events: mpsc::UnboundedSender<()>,
    ) -> Result<Self, crate::bilibili::client::ApiError> {
        let close_to_tray = AtomicBool::new(config.close_to_tray);
        Ok(Self {
            app,
            client: BiliClient::new()?,
            config: Mutex::new(config),
            close_to_tray,
            writer,
            connection: Mutex::new(ConnectionState::default()),
            live: Mutex::new(LiveRuntime::default()),
            qr: Mutex::new(QrRuntime::default()),
            relay_signals,
            config_events,
        })
    }

    pub async fn config_snapshot(&self) -> AppConfig {
        self.config.lock().await.clone()
    }

    pub async fn credentials(&self) -> Credentials {
        let config = self.config.lock().await;
        Credentials {
            cookie: config.cookie_string(),
            csrf: config.cookie("bili_jct").unwrap_or_default().to_owned(),
            uid: config.uid,
            room_id: config.room_id,
            img_key: config.img_url.clone(),
            sub_key: config.sub_url.clone(),
        }
    }

    /// Applies a mutation and schedules a debounced write without emitting an
    /// event. High-frequency callers pair this with schedule_config_event to
    /// coalesce a burst of edits.
    pub async fn set_config_quiet(&self, mutate: impl FnOnce(&mut AppConfig)) -> AppConfig {
        let config = {
            let mut guard = self.config.lock().await;
            mutate(&mut guard);
            self.close_to_tray
                .store(guard.close_to_tray, Ordering::Relaxed);
            guard.clone()
        };

        self.writer.schedule();
        config
    }

    /// Applies a mutation, broadcasts the new config to every window and
    /// schedules a debounced write.
    pub async fn set_config(&self, mutate: impl FnOnce(&mut AppConfig)) -> AppConfig {
        let config = self.set_config_quiet(mutate).await;
        let _ = self
            .app
            .emit("config-changed", FrontendConfig::from(&config));
        config
    }

    /// Applies a mutation only when it reports a change, avoiding a full
    /// config clone and broadcast for no-op updates such as repeated cookies.
    pub async fn set_config_if(
        &self,
        mutate: impl FnOnce(&mut AppConfig) -> bool,
    ) -> Option<AppConfig> {
        let config = {
            let mut guard = self.config.lock().await;
            if !mutate(&mut guard) {
                return None;
            }
            self.close_to_tray
                .store(guard.close_to_tray, Ordering::Relaxed);
            guard.clone()
        };

        self.writer.schedule();
        let _ = self
            .app
            .emit("config-changed", FrontendConfig::from(&config));
        Some(config)
    }

    pub async fn apply_session_cookies(&self, cookies: &[CookiePair]) {
        if cookies.is_empty() {
            return;
        }
        self.set_config_if(|config| config.merge_cookies(cookies))
            .await;
    }
}

/// Queues a debounced config broadcast without spawning a task per edit.
pub fn schedule_config_event(state: &SharedState) {
    let _ = state.config_events.send(());
}

/// Runs the single debounce loop behind `schedule_config_event`.
pub fn spawn_config_events(state: SharedState, mut receiver: mpsc::UnboundedReceiver<()>) {
    tauri::async_runtime::spawn(async move {
        while receiver.recv().await.is_some() {
            tokio::time::sleep(Duration::from_millis(150)).await;
            while receiver.try_recv().is_ok() {}

            let config = state.config_snapshot().await;
            let _ = state
                .app
                .emit("config-changed", FrontendConfig::from(&config));
        }
    });
}
