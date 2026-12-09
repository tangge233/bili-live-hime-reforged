use std::sync::Arc;
use std::time::Instant;

use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::bilibili::client::BiliClient;
use crate::bilibili::Credentials;
use crate::config::model::AppConfig;
use crate::config::store::ConfigWriter;
use crate::models::CookiePair;
use crate::relay::RelaySignal;

#[derive(Default)]
pub struct ConnectionState {
    pub handle: Option<JoinHandle<()>>,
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
    pub writer: ConfigWriter,
    pub connection: Mutex<ConnectionState>,
    pub live: Mutex<LiveRuntime>,
    pub qr: Mutex<QrRuntime>,
    pub relay_signals: tokio::sync::mpsc::UnboundedSender<RelaySignal>,
}

pub type SharedState = Arc<AppState>;

impl AppState {
    pub fn new(
        app: AppHandle,
        config: AppConfig,
        writer: ConfigWriter,
        relay_signals: tokio::sync::mpsc::UnboundedSender<RelaySignal>,
    ) -> Self {
        Self {
            app,
            client: BiliClient::new().expect("failed to build HTTP client"),
            config: Mutex::new(config),
            writer,
            connection: Mutex::new(ConnectionState::default()),
            live: Mutex::new(LiveRuntime::default()),
            qr: Mutex::new(QrRuntime::default()),
            relay_signals,
        }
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

    /// Applies a mutation, broadcasts the new config to every window and
    /// schedules a debounced write.
    pub async fn set_config(&self, mutate: impl FnOnce(&mut AppConfig)) -> AppConfig {
        let config = {
            let mut guard = self.config.lock().await;
            mutate(&mut guard);
            guard.clone()
        };

        let _ = self.app.emit("config-changed", &config);
        self.writer.schedule();
        config
    }

    pub async fn apply_session_cookies(&self, cookies: &[CookiePair]) {
        if cookies.is_empty() {
            return;
        }
        self.set_config(|config| config.merge_cookies(cookies))
            .await;
    }
}
