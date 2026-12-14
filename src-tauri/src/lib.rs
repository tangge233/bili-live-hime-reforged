mod bilibili;
mod commands;
mod config;
mod connection;
mod danmaku;
mod models;
mod relay;
mod relay_controller;
mod state;
mod storage;
mod utils;

#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, PhysicalPosition, RunEvent, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tokio::sync::Mutex;

use crate::commands::auth::{
    auth_login_cookie, auth_logout, auth_qr_cancel, auth_qr_start, bootstrap,
};
use crate::commands::config::{
    config_get, config_update, history_area_remove, history_title_remove,
};
use crate::commands::danmaku::{
    comment_connect, comment_disconnect, comment_is_connected, danmaku_send,
};
use crate::commands::live::{live_start, live_stop};
use crate::commands::manager::{
    manager_admin_add, manager_admin_remove, manager_admins_list, manager_blocked_word_add,
    manager_blocked_word_remove, manager_blocked_words, manager_contribution_rank,
    manager_room_silent_get, manager_room_silent_set, manager_silent_add, manager_silent_list,
    manager_silent_remove, manager_silent_search,
};
use crate::commands::relay::relay_sync;
use crate::commands::room_settings::{
    live_announcement_get, live_announcement_update, live_cover_get, live_cover_update,
    live_update_area, live_update_title,
};
use crate::state::SharedState;

static TRAY_AVAILABLE: AtomicBool = AtomicBool::new(false);
static EXIT_CLEANUP_STARTED: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "linux")]
fn tray_backend_available() -> bool {
    [
        "libayatana-appindicator3.so.1",
        "libappindicator3.so.1",
        "libayatana-appindicator3.so",
        "libappindicator3.so",
    ]
    .iter()
    .copied()
    .any(|name| {
        // SAFETY: loading a library only runs its initializers; the handle is
        // dropped immediately and no foreign symbol is called here.
        unsafe { libloading::Library::new(name).is_ok() }
    })
}

#[cfg(not(target_os = "linux"))]
fn tray_backend_available() -> bool {
    true
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn position_comments_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("comments") else {
        return Ok(());
    };
    let Some(monitor) = window.primary_monitor()? else {
        return Ok(());
    };

    let monitor_position = monitor.position();
    let monitor_size = monitor.size();
    let window_size = window.outer_size()?;
    let margin = 20_i32;
    let available_width = monitor_size.width.saturating_sub(window_size.width) as i32;
    let x = monitor_position.x + (available_width - margin).max(0);
    let y = monitor_position.y + margin;

    window.set_position(PhysicalPosition::new(x, y))
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    if !tray_backend_available() {
        eprintln!("Tray backend is unavailable; disabling tray and close-to-tray");
        return Ok(());
    }

    let show = MenuItem::with_id(app, "show", "显示主窗口", true, None::<&str>)?;
    let toggle_comments = MenuItem::with_id(
        app,
        "toggle-comments",
        "显示 / 隐藏弹幕窗",
        true,
        None::<&str>,
    )?;
    let reset_comments_position = MenuItem::with_id(
        app,
        "reset-comments-position",
        "重置弹幕窗位置",
        true,
        None::<&str>,
    )?;
    let toggle_click_through = MenuItem::with_id(
        app,
        "toggle-click-through",
        "切换弹幕鼠标穿透",
        true,
        None::<&str>,
    )?;
    let toggle_live = MenuItem::with_id(app, "toggle-live", "开始 / 停止直播", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &show,
            &toggle_comments,
            &reset_comments_position,
            &toggle_click_through,
            &toggle_live,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("哔哩哔哩直播姬（仮）")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "toggle-comments" => {
                let _ = app.emit("tray-toggle-comments", ());
            }
            "reset-comments-position" => {
                let _ = position_comments_window(app);
                let _ = app.emit("comments-position-reset", ());
            }
            "toggle-click-through" => {
                let _ = app.emit("tray-toggle-click-through", ());
            }
            "toggle-live" => {
                let _ = app.emit("tray-toggle-live", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    match builder.build(app) {
        Ok(_) => TRAY_AVAILABLE.store(true, Ordering::Relaxed),
        Err(error) => eprintln!("Failed to create tray icon: {error}"),
    }

    Ok(())
}

fn setup_global_shortcuts(app: &tauri::App) {
    if let Err(error) =
        app.global_shortcut()
            .on_shortcut("CommandOrControl+Shift+H", |app, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    let _ = app.emit("shortcut-toggle-comments", ());
                }
            })
    {
        eprintln!("Failed to register comments shortcut: {error}");
    }

    if let Err(error) =
        app.global_shortcut()
            .on_shortcut("CommandOrControl+Shift+L", |app, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    let _ = app.emit("shortcut-toggle-live", ());
                }
            })
    {
        eprintln!("Failed to register live shortcut: {error}");
    }

    if let Err(error) =
        app.global_shortcut()
            .on_shortcut("CommandOrControl+Shift+M", |app, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    show_main_window(app);
                }
            })
    {
        eprintln!("Failed to register show-window shortcut: {error}");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // Create the config directory in Rust so the WebView does not need
            // broad filesystem permissions.
            storage::ensure_config_dir(app.handle()).map_err(std::io::Error::other)?;

            let config = config::store::load(app.handle());
            let (writer, receiver) = config::store::ConfigWriter::channel();
            let (relay_signals, relay_receiver) = tokio::sync::mpsc::unbounded_channel();
            let (config_events, config_event_receiver) = tokio::sync::mpsc::unbounded_channel();
            let state: SharedState = Arc::new(
                state::AppState::new(
                    app.handle().clone(),
                    config,
                    writer,
                    relay_signals,
                    config_events,
                )
                .map_err(std::io::Error::other)?,
            );
            let relay_state: relay::RelayAppState =
                Arc::new(Mutex::new(relay::RelayState::default()));

            config::store::spawn_writer(app.handle().clone(), state.clone(), receiver);
            state::spawn_config_events(state.clone(), config_event_receiver);
            commands::live::spawn_poller(state.clone());
            relay_controller::spawn(state.clone(), relay_state.clone(), relay_receiver);

            app.manage(relay_state);
            app.manage(state);

            setup_tray(app)?;
            setup_global_shortcuts(app);

            position_comments_window(app.handle())?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            auth_qr_start,
            auth_qr_cancel,
            auth_login_cookie,
            auth_logout,
            config_get,
            config_update,
            history_title_remove,
            history_area_remove,
            live_start,
            live_stop,
            live_update_title,
            live_update_area,
            live_announcement_get,
            live_announcement_update,
            live_cover_get,
            live_cover_update,
            manager_admins_list,
            manager_admin_add,
            manager_admin_remove,
            manager_silent_list,
            manager_silent_search,
            manager_silent_add,
            manager_silent_remove,
            manager_room_silent_get,
            manager_room_silent_set,
            manager_blocked_words,
            manager_blocked_word_add,
            manager_blocked_word_remove,
            manager_contribution_rank,
            comment_connect,
            comment_disconnect,
            comment_is_connected,
            danmaku_send,
            relay_sync,
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application");

    app.run(move |_app_handle, _event| match &_event {
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::CloseRequested { api, .. },
            ..
        } if label == "main" => {
            let state = _app_handle.state::<SharedState>();
            if TRAY_AVAILABLE.load(Ordering::Relaxed) && state.close_to_tray.load(Ordering::Relaxed)
            {
                api.prevent_close();
                if let Some(window) = _app_handle.get_webview_window("main") {
                    let _ = window.hide();
                }
            } else {
                _app_handle.exit(0);
            }
        }
        RunEvent::ExitRequested { api, .. } => {
            if EXIT_CLEANUP_STARTED.swap(true, Ordering::SeqCst) {
                return;
            }
            api.prevent_exit();

            let app = _app_handle.clone();
            tauri::async_runtime::spawn(async move {
                let state = app.state::<SharedState>().inner().clone();
                let relay_state = app.state::<relay::RelayAppState>().inner().clone();
                relay::stop(&relay_state).await;
                commands::danmaku::stop_connection(&state).await;

                let config = state.config_snapshot().await;
                let save_app = app.clone();
                match tokio::task::spawn_blocking(move || config::store::save(&save_app, &config))
                    .await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => eprintln!("Failed to flush config on exit: {error}"),
                    Err(error) => eprintln!("Failed to flush config on exit task: {error}"),
                }
                app.exit(0);
            });
        }
        _ => (),
    });
}
