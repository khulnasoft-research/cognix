use tauri_plugin_shell::ShellExt;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use tokio::process::{Child, Command};
use tokio::sync::OnceCell;

const COGNIX_SERVE_CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const COGNIX_SERVE_CONNECT_RETRY_DELAY: Duration = Duration::from_millis(100);
const LOCALHOST: &str = "127.0.0.1";
// ---------------------------------------------------------------------------
// CognixServeProcess — singleton that owns the long-lived `cognix serve` child
// ---------------------------------------------------------------------------

/// A long-lived `cognix serve` process that accepts WebSocket connections.
///
/// Each WebSocket connection to the `/acp` endpoint creates an independent
/// ACP agent inside the server, so a single process can serve any number of
/// concurrent sessions.
pub struct CognixServeProcess {
    port: u16,
    _child: Child,
}

/// Global singleton — initialised once at app startup.
static COGNIX_SERVE: OnceCell<CognixServeProcess> = OnceCell::const_new();

impl CognixServeProcess {
    /// Return the WebSocket URL for connecting to this server.
    pub fn ws_url(&self) -> String {
        format!("ws://{LOCALHOST}:{}/acp", self.port)
    }

    /// Get a reference to the running process, or an error if it was never
    /// started (should not happen in normal operation).
    pub async fn get(app_handle: tauri::AppHandle) -> Result<&'static CognixServeProcess, String> {
        COGNIX_SERVE
            .get_or_try_init(|| async { Self::spawn(app_handle).await })
            .await
    }

    async fn spawn(app_handle: tauri::AppHandle) -> Result<CognixServeProcess, String> {
        let port = reserve_free_port()?;

        // Use a stable working directory for the long-lived server process.
        // Individual sessions will set their own cwd via the ACP protocol.
        let working_dir = default_serve_working_dir();
        std::fs::create_dir_all(&working_dir).map_err(|e| {
            format!(
                "Failed to create cognix serve working directory {}: {e}",
                working_dir.display()
            )
        })?;

        let mut command: Command = get_cognix_command(&app_handle)?;
        let binary_display = command.as_std().get_program().to_string_lossy().to_string();

        command
            .arg("serve")
            .arg("--host")
            .arg(LOCALHOST)
            .arg("--port")
            .arg(port.to_string())
            .current_dir(&working_dir)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true);

        log::info!(
            "Spawning long-lived cognix serve: binary={binary_display} port={port} cwd={}",
            working_dir.display(),
        );

        let mut child = command.spawn().map_err(|error| {
            format!(
                "Failed to spawn cognix serve (binary: {binary_display}, cwd: {}): {error}",
                working_dir.display()
            )
        })?;

        wait_for_server_ready(port, &mut child).await?;

        log::info!("Cognix serve is ready on port {port}");

        Ok(CognixServeProcess {
            port,
            _child: child,
        })
    }
}

pub fn get_cognix_command(app_handle: &tauri::AppHandle) -> Result<Command, String> {
    if let Ok(override_path) = std::env::var("COGNIX_BIN") {
        Ok(Command::new(override_path))
    } else {
        let tauri_command = app_handle
            .shell()
            .sidecar("cognix")
            .map_err(|e| format!("could not resolve cognix binary: {e}"))?;
        let std_command: std::process::Command = tauri_command.into();
        Ok(std_command.into())
    }
}

async fn wait_for_server_ready(port: u16, child: &mut Child) -> Result<(), String> {
    let deadline = Instant::now() + COGNIX_SERVE_CONNECT_TIMEOUT;
    let addr = format!("{LOCALHOST}:{port}");

    loop {
        match tokio::net::TcpStream::connect(&addr).await {
            Ok(_) => return Ok(()),
            Err(_) => {
                if let Some(status) = child
                    .try_wait()
                    .map_err(|e| format!("Failed to poll cognix serve process: {e}"))?
                {
                    return Err(format!(
                        "Cognix serve exited before becoming ready: {status}"
                    ));
                }

                if Instant::now() >= deadline {
                    return Err(format!("Timed out waiting for cognix serve on port {port}"));
                }

                tokio::time::sleep(COGNIX_SERVE_CONNECT_RETRY_DELAY).await;
            }
        }
    }
}

fn default_serve_working_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join(".cognix")
        .join("artifacts")
}

fn reserve_free_port() -> Result<u16, String> {
    let listener = std::net::TcpListener::bind((LOCALHOST, 0))
        .map_err(|error| format!("Failed to reserve Cognix serve port: {error}"))?;
    listener
        .local_addr()
        .map(|address| address.port())
        .map_err(|error| format!("Failed to resolve reserved Cognix serve port: {error}"))
}
