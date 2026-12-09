use std::time::Duration;

use serde_json::{Map, Value};
use tauri::AppHandle;
use tokio::sync::mpsc;
use tokio::time::sleep;

use crate::config::model::AppConfig;
use crate::config::sanitize::{
    apply_secrets, has_legacy_secrets, migrate_legacy_secrets, sanitize_public, sanitize_secrets,
    split_config,
};
use crate::state::SharedState;
use crate::storage;

fn parse_json(raw: Option<String>, label: &str) -> Value {
    let Some(raw) = raw else {
        return Value::Object(Map::new());
    };
    if raw.trim().is_empty() {
        return Value::Object(Map::new());
    }

    match serde_json::from_str::<Value>(&raw) {
        Ok(value @ Value::Object(_)) => value,
        _ => {
            eprintln!("Ignoring malformed {label} config");
            Value::Object(Map::new())
        }
    }
}

pub fn load(app: &AppHandle) -> AppConfig {
    let public_raw = storage::load_config(app).unwrap_or_else(|error| {
        eprintln!("Failed to load app config: {error}");
        None
    });
    let secret_raw = storage::load_secrets(app).unwrap_or_else(|error| {
        eprintln!("Failed to load app secrets: {error}");
        None
    });

    let mut public_value = parse_json(public_raw, "public");
    let mut secrets_value = parse_json(secret_raw, "secret");
    let needs_migration = has_legacy_secrets(&public_value);
    migrate_legacy_secrets(&mut public_value, &mut secrets_value);

    let config = apply_secrets(
        sanitize_public(Some(&public_value)),
        sanitize_secrets(Some(&secrets_value)),
    );

    if needs_migration {
        if let Err(error) = save(app, &config) {
            eprintln!("Failed to migrate app config: {error}");
        }
    }

    config
}

pub fn save(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let (public, secrets) = split_config(config);
    let public_json = serde_json::to_string_pretty(&public)
        .map_err(|error| format!("failed to encode app config: {error}"))?;
    let secrets_json = serde_json::to_string(&secrets)
        .map_err(|error| format!("failed to encode app secrets: {error}"))?;

    // Persist secrets first so a failed credential write cannot leave the
    // public file pointing at credentials that were never stored.
    storage::save_secrets(app, &secrets_json)?;
    storage::save_config(app, &public_json)?;
    Ok(())
}

pub fn clear_secrets(app: &AppHandle) -> Result<(), String> {
    storage::clear_secrets(app)
}

pub struct ConfigWriter {
    sender: mpsc::UnboundedSender<()>,
}

impl ConfigWriter {
    pub fn channel() -> (Self, mpsc::UnboundedReceiver<()>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        (Self { sender }, receiver)
    }

    pub fn schedule(&self) {
        let _ = self.sender.send(());
    }
}

/// Coalesces rapid config edits (title typing, cookie refreshes) into one
/// write one second after the last change.
pub fn spawn_writer(app: AppHandle, state: SharedState, mut receiver: mpsc::UnboundedReceiver<()>) {
    tauri::async_runtime::spawn(async move {
        let mut last_public: Option<String> = None;
        let mut last_secrets: Option<String> = None;

        while receiver.recv().await.is_some() {
            sleep(Duration::from_millis(1_000)).await;
            while receiver.try_recv().is_ok() {}

            let config = state.config_snapshot().await;
            let (public, secrets) = split_config(&config);
            let Ok(public_json) = serde_json::to_string_pretty(&public) else {
                continue;
            };
            let Ok(secrets_json) = serde_json::to_string(&secrets) else {
                continue;
            };

            if last_secrets.as_deref() != Some(secrets_json.as_str()) {
                if let Err(error) = storage::save_secrets(&app, &secrets_json) {
                    eprintln!("Failed to save app secrets: {error}");
                } else {
                    last_secrets = Some(secrets_json);
                }
            }

            if last_public.as_deref() != Some(public_json.as_str()) {
                if let Err(error) = storage::save_config(&app, &public_json) {
                    eprintln!("Failed to save app config: {error}");
                } else {
                    last_public = Some(public_json);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use crate::config::sanitize::split_config;
    use crate::models::CookiePair;

    use super::*;

    #[test]
    fn split_round_trips_public_values() {
        let config = AppConfig {
            uid: 7,
            room_title: "hello".to_owned(),
            cookies: vec![CookiePair {
                name: "SESSDATA".to_owned(),
                value: "secret".to_owned(),
            }],
            ..AppConfig::default()
        };

        let (public, secrets) = split_config(&config);

        assert_eq!(public["uid"], 7);
        assert_eq!(public["roomTitle"], "hello");
        assert!(secrets.get("cookies").is_some());
    }
}
