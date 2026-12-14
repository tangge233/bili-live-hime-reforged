use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::{mpsc, Mutex};
use tokio::time::{sleep, timeout};

const MAX_PENDING_BYTES: usize = 32 * 1024 * 1024;
const TARGET_TIMEOUT: Duration = Duration::from_secs(60);
const RESTART_DELAY: Duration = Duration::from_millis(800);
const CHILD_STOP_TIMEOUT: Duration = Duration::from_secs(2);
const RUNNER_STOP_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct RelayState {
    control: Option<mpsc::Sender<RelayControl>>,
    handle: Option<tokio::task::JoinHandle<()>>,
    // Identifies the task that owns the fields above. A finishing task may
    // only clear the state when it is still the current generation, so a
    // quick stop/start cycle cannot have its new runner erased by the old one.
    generation: u64,
}

pub type RelayAppState = Arc<Mutex<RelayState>>;

enum RelayControl {
    Stop,
    Abort { session: u64 },
    Target { session: u64, url: String },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RelayStatusEvent {
    state: &'static str,
    message: String,
    session: u64,
    running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayStreamKind {
    Started,
    Ended,
}

/// Internal signal consumed by the relay controller to start or stop a live
/// session. It is separate from the UI status events so business decisions do
/// not depend on the WebView event bus.
#[derive(Debug, Clone)]
pub struct RelaySignal {
    pub event: RelayStreamKind,
    pub reason: String,
    pub session: u64,
}

enum SessionEnd {
    Stop,
    Restart,
    Fatal,
}

fn emit_status(
    app: &AppHandle,
    state: &'static str,
    message: impl Into<String>,
    session: u64,
    running: bool,
) {
    let _ = app.emit(
        "relay-status",
        RelayStatusEvent {
            state,
            message: message.into(),
            session,
            running,
        },
    );
}

fn send_stream_signal(
    signals: &mpsc::UnboundedSender<RelaySignal>,
    event: RelayStreamKind,
    reason: &'static str,
    session: u64,
) {
    let _ = signals.send(RelaySignal {
        event,
        reason: reason.to_owned(),
        session,
    });
}

fn validate_port(port: u16) -> Result<(), String> {
    if !(1024..=65535).contains(&port) {
        return Err("监听端口必须在 1024-65535 之间".to_string());
    }
    Ok(())
}

fn validate_stream_key(key: &str) -> Result<(), String> {
    if key.is_empty()
        || key.len() > 64
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err("推流密钥只能包含字母、数字、- 和 _，长度 1-64".to_string());
    }
    Ok(())
}

fn validate_target(url: &str) -> Result<(), String> {
    if url.is_empty() || url.len() > 8192 {
        return Err("推流地址为空或过长".to_string());
    }
    if !url.starts_with("rtmp://") && !url.starts_with("rtmps://") && !url.starts_with("srt://") {
        return Err("只支持 rtmp / rtmps / srt 推流地址".to_string());
    }
    Ok(())
}

pub async fn start(
    app: AppHandle,
    state: &RelayAppState,
    port: u16,
    key: String,
    signals: mpsc::UnboundedSender<RelaySignal>,
) -> Result<(), String> {
    validate_port(port)?;
    validate_stream_key(&key)?;

    let mut guard = state.lock().await;
    if guard.control.is_some() {
        return Err("推流转发已在运行".to_string());
    }

    let (control_tx, control_rx) = mpsc::channel(8);
    guard.generation = guard.generation.wrapping_add(1);
    let generation = guard.generation;
    guard.control = Some(control_tx);

    let task_state = state.clone();
    let handle = tokio::spawn(async move {
        run(app, port, key, control_rx, signals).await;
        // A fatal error must release the slot so the frontend can retry.
        let mut guard = task_state.lock().await;
        if guard.generation == generation {
            guard.control = None;
            guard.handle = None;
        }
    });
    guard.handle = Some(handle);

    Ok(())
}

pub async fn stop(state: &RelayAppState) {
    let (control, handle) = {
        let mut guard = state.lock().await;
        // Invalidate the running task before releasing the lock so its
        // cleanup cannot overwrite state belonging to the next runner.
        guard.generation = guard.generation.wrapping_add(1);
        (guard.control.take(), guard.handle.take())
    };

    if let Some(control) = control {
        let _ = control.send(RelayControl::Stop).await;
    }

    if let Some(mut handle) = handle {
        // Wait for ffmpeg children to be reaped before a caller starts a new
        // runner; otherwise the old listener may still hold the port.
        if timeout(RUNNER_STOP_TIMEOUT, &mut handle).await.is_err() {
            handle.abort();
        }
    }
}

/// Clones the control sender and releases the state lock before returning.
///
/// The channel is bounded, so a send can block until the runner drains it. The
/// runner may be busy writing a large pending buffer without polling the
/// channel, so holding the state lock across the send would deadlock stop,
/// which needs the same lock.
async fn control_sender(state: &RelayAppState) -> Result<mpsc::Sender<RelayControl>, String> {
    let guard = state.lock().await;
    guard
        .control
        .clone()
        .ok_or_else(|| "推流转发未运行".to_string())
}

pub async fn set_target(state: &RelayAppState, session: u64, url: String) -> Result<(), String> {
    validate_target(&url)?;

    let control = control_sender(state).await?;
    control
        .send(RelayControl::Target { session, url })
        .await
        .map_err(|_| "推流转发已停止".to_string())
}

pub async fn abort(state: &RelayAppState, session: u64) -> Result<(), String> {
    let control = control_sender(state).await?;
    control
        .send(RelayControl::Abort { session })
        .await
        .map_err(|_| "推流转发已停止".to_string())
}

async fn run(
    app: AppHandle,
    port: u16,
    key: String,
    mut control: mpsc::Receiver<RelayControl>,
    signals: mpsc::UnboundedSender<RelaySignal>,
) {
    let ingest_url = format!("rtmp://127.0.0.1:{port}/live/{key}");
    let mut session = 0u64;

    loop {
        session = session.wrapping_add(1);
        match run_session(&app, &ingest_url, session, &mut control, &signals).await {
            SessionEnd::Stop => return,
            SessionEnd::Fatal => return,
            SessionEnd::Restart => sleep(RESTART_DELAY).await,
        }
    }
}

async fn run_session(
    app: &AppHandle,
    ingest_url: &str,
    session: u64,
    control: &mut mpsc::Receiver<RelayControl>,
    signals: &mpsc::UnboundedSender<RelaySignal>,
) -> SessionEnd {
    emit_status(app, "listening", "等待 OBS 推流", session, true);

    let mut ingest = match spawn_ingest(ingest_url) {
        Ok(child) => child,
        Err(error) => {
            emit_status(app, "error", error, session, false);
            return SessionEnd::Fatal;
        }
    };

    let Some(mut stdout) = ingest.stdout.take() else {
        stop_ingest(&mut ingest).await;
        emit_status(app, "error", "无法读取 ffmpeg 输出", session, false);
        return SessionEnd::Fatal;
    };

    let mut pending = Vec::with_capacity(128 * 1024);
    let mut chunk = vec![0u8; 64 * 1024];

    let got_data = loop {
        tokio::select! {
            message = control.recv() => {
                match message {
                    Some(RelayControl::Stop) | None => {
                        stop_ingest(&mut ingest).await;
                        emit_status(app, "stopped", "推流转发已停止", session, false);
                        return SessionEnd::Stop;
                    }
                    _ => continue,
                }
            }
            read = stdout.read(&mut chunk) => {
                match read {
                    Ok(0) => break false,
                    Ok(size) => {
                        pending.extend_from_slice(&chunk[..size]);
                        break true;
                    }
                    Err(error) => {
                        emit_status(app, "error", format!("读取 OBS 流失败: {error}"), session, true);
                        stop_ingest(&mut ingest).await;
                        return SessionEnd::Restart;
                    }
                }
            }
        }
    };

    if !got_data {
        let status = ingest.wait().await;
        let successful = status.map(|status| status.success()).unwrap_or(false);
        let _ = ingest.kill().await;

        if !successful {
            emit_status(
                app,
                "error",
                "无法启动本地 RTMP 监听，请检查端口占用和 ffmpeg 是否安装",
                session,
                false,
            );
            return SessionEnd::Fatal;
        }

        return SessionEnd::Restart;
    }

    send_stream_signal(signals, RelayStreamKind::Started, "obs", session);
    emit_status(
        app,
        "detected",
        "已检测到 OBS 推流，等待开播",
        session,
        true,
    );

    let deadline = sleep(TARGET_TIMEOUT);
    tokio::pin!(deadline);

    let target = loop {
        tokio::select! {
            message = control.recv() => {
                match message {
                    Some(RelayControl::Stop) | None => {
                        stop_ingest(&mut ingest).await;
                        send_stream_signal(signals, RelayStreamKind::Ended, "relay", session);
                        emit_status(app, "stopped", "推流转发已停止", session, false);
                        return SessionEnd::Stop;
                    }
                    Some(RelayControl::Abort { session: target_session }) if target_session == session => {
                        stop_ingest(&mut ingest).await;
                        send_stream_signal(signals, RelayStreamKind::Ended, "relay", session);
                        return SessionEnd::Restart;
                    }
                    Some(RelayControl::Target { session: target_session, url }) if target_session == session => {
                        break Some(url);
                    }
                    _ => continue,
                }
            }
            read = stdout.read(&mut chunk) => {
                match read {
                    Ok(0) => {
                        stop_ingest(&mut ingest).await;
                        send_stream_signal(signals, RelayStreamKind::Ended, "obs", session);
                        return SessionEnd::Restart;
                    }
                    Ok(size) => {
                        pending.extend_from_slice(&chunk[..size]);
                        if pending.len() > MAX_PENDING_BYTES {
                            stop_ingest(&mut ingest).await;
                            emit_status(app, "error", "推流数据积压过多，已中断本次转发", session, true);
                            send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
                            return SessionEnd::Restart;
                        }
                    }
                    Err(error) => {
                        stop_ingest(&mut ingest).await;
                        emit_status(app, "error", format!("读取 OBS 流失败: {error}"), session, true);
                        send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
                        return SessionEnd::Restart;
                    }
                }
            }
            _ = &mut deadline => {
                stop_ingest(&mut ingest).await;
                emit_status(app, "error", "等待开播超时，已中断本次转发", session, true);
                send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
                return SessionEnd::Restart;
            }
        }
    };

    let Some(url) = target else {
        stop_ingest(&mut ingest).await;
        send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
        return SessionEnd::Restart;
    };

    let mut push = match spawn_push(&url) {
        Ok(child) => child,
        Err(error) => {
            stop_ingest(&mut ingest).await;
            emit_status(app, "error", error, session, true);
            send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
            return SessionEnd::Restart;
        }
    };

    let Some(stdin) = push.stdin.take() else {
        stop_ingest(&mut ingest).await;
        let _ = push.kill().await;
        emit_status(app, "error", "无法打开转发进程输入", session, true);
        send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
        return SessionEnd::Restart;
    };

    let (writer_tx, writer_rx) = mpsc::channel::<Vec<u8>>(8);
    let writer = tokio::spawn(write_push_stdin(stdin, writer_rx));
    let mut pending_write = if pending.is_empty() {
        None
    } else {
        Some(std::mem::take(&mut pending))
    };

    emit_status(app, "forwarding", "正在转发到哔哩哔哩", session, true);

    let outcome = loop {
        tokio::select! {
            message = control.recv() => {
                match message {
                    Some(RelayControl::Stop) | None => break SessionEnd::Stop,
                    Some(RelayControl::Abort { session: target_session }) if target_session == session => {
                        break SessionEnd::Restart;
                    }
                    _ => continue,
                }
            }
            permit = writer_tx.reserve(), if pending_write.is_some() => {
                match permit {
                    Ok(permit) => {
                        if let Some(data) = pending_write.take() {
                            permit.send(data);
                        }
                    }
                    Err(_) => {
                        emit_status(app, "error", "转发进程输入已关闭", session, true);
                        send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
                        break SessionEnd::Restart;
                    }
                }
            }
            read = stdout.read(&mut chunk), if pending_write.is_none() => {
                match read {
                    Ok(0) => {
                        send_stream_signal(signals, RelayStreamKind::Ended, "obs", session);
                        break SessionEnd::Restart;
                    }
                    Ok(size) => {
                        pending_write = Some(chunk[..size].to_vec());
                    }
                    Err(error) => {
                        emit_status(app, "error", format!("读取 OBS 流失败: {error}"), session, true);
                        send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
                        break SessionEnd::Restart;
                    }
                }
            }
            status = push.wait() => {
                let message = match status {
                    Ok(status) if status.success() => "转发进程已结束".to_string(),
                    Ok(status) => format!("转发进程异常退出 ({status})"),
                    Err(error) => format!("等待转发进程失败: {error}"),
                };
                emit_status(app, "error", message, session, true);
                send_stream_signal(signals, RelayStreamKind::Ended, "error", session);
                break SessionEnd::Restart;
            }
        }
    };

    drop(pending_write);
    drop(writer_tx);
    let _ = timeout(CHILD_STOP_TIMEOUT, push.wait()).await;
    let _ = push.kill().await;
    writer.abort();
    let _ = writer.await;
    stop_ingest(&mut ingest).await;

    match outcome {
        SessionEnd::Stop => {
            emit_status(app, "stopped", "推流转发已停止", session, false);
        }
        SessionEnd::Restart | SessionEnd::Fatal => {
            emit_status(app, "listening", "等待 OBS 推流", session, true);
        }
    }

    outcome
}

fn spawn_ingest(ingest_url: &str) -> Result<Child, String> {
    let mut command = Command::new("ffmpeg");
    command
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "flv",
            "-listen",
            "1",
            "-i",
            ingest_url,
            "-c",
            "copy",
            "-f",
            "flv",
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let mut child = command
        .spawn()
        .map_err(|error| format!("无法启动 ffmpeg: {error}"))?;

    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(log_stderr(stderr, "relay-ingest", None));
    }

    Ok(child)
}

fn spawn_push(url: &str) -> Result<Child, String> {
    let format = if url.starts_with("srt://") {
        "mpegts"
    } else {
        "flv"
    };

    let mut command = Command::new("ffmpeg");
    command
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "flv",
            "-i",
            "pipe:0",
            "-c",
            "copy",
            "-f",
            format,
        ])
        .arg(url)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let mut child = command
        .spawn()
        .map_err(|error| format!("无法启动 ffmpeg: {error}"))?;

    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(log_stderr(stderr, "relay-push", Some(url.to_string())));
    }

    Ok(child)
}

async fn log_stderr(
    stderr: tokio::process::ChildStderr,
    label: &'static str,
    secret: Option<String>,
) {
    let mut lines = BufReader::new(stderr).lines();

    while let Ok(Some(line)) = lines.next_line().await {
        let line = match &secret {
            Some(secret) => line.replace(secret, "<push-url>"),
            None => line,
        };
        eprintln!("[{label}] {line}");
    }
}

async fn write_push_stdin(
    mut stdin: ChildStdin,
    mut receiver: mpsc::Receiver<Vec<u8>>,
) -> std::io::Result<()> {
    while let Some(chunk) = receiver.recv().await {
        stdin.write_all(&chunk).await?;
    }
    stdin.shutdown().await
}

async fn stop_ingest(ingest: &mut Child) {
    let _ = ingest.kill().await;
    let _ = ingest.wait().await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_listen_port_range() {
        assert!(validate_port(1024).is_ok());
        assert!(validate_port(1935).is_ok());
        assert!(validate_port(65535).is_ok());
        assert!(validate_port(1023).is_err());
    }

    #[test]
    fn validates_stream_key_characters() {
        assert!(validate_stream_key("hime").is_ok());
        assert!(validate_stream_key("live_key-1").is_ok());
        assert!(validate_stream_key("").is_err());
        assert!(validate_stream_key("bad key").is_err());
        assert!(validate_stream_key("bad/key").is_err());
        assert!(validate_stream_key(&"a".repeat(65)).is_err());
    }

    #[test]
    fn validates_forward_target_scheme() {
        assert!(validate_target("rtmp://example.com/live/key").is_ok());
        assert!(validate_target("rtmps://example.com/live/key").is_ok());
        assert!(validate_target("srt://example.com:9000?streamid=x").is_ok());
        assert!(validate_target("http://example.com/live").is_err());
        assert!(validate_target("file:///tmp/stream").is_err());
        assert!(validate_target("").is_err());
    }
}
