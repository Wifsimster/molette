//! The link to the agent, the background service: launch, connect, observe,
//! reconnect.
//!
//! Handshake and observation policy belong to `molette_ipc::client`; this
//! module only keeps the current client and snapshot and tells the web view
//! when either changes.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use molette_ipc::client::{ConnectError, Observer, ProtocolSkew, connect_as};
use molette_ipc::{AgentClient, AgentSnapshot, ClientKind};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tracing::{info, warn};

use crate::error::AppError;

/// Tells the web view to ask for the state again.
pub const STATE_CHANGED: &str = "state-changed";

const RETRY: Duration = Duration::from_secs(1);
/// Unreachable attempts between two launches of the agent binary.
const ATTEMPTS_PER_SPAWN: u32 = 15;

const AGENT: &str = "molette-agent.exe";
const OVERLAY: &str = "molette-overlay.exe";
const APP: &str = "molette.exe";
/// How long the agent gets to hand the mouse back to its firmware.
const FAREWELL: Duration = Duration::from_secs(2);
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Set while an update replaces the agent, which must then stay stopped.
static STOPPED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LinkStatus {
    Connecting,
    Connected,
    /// No agent answers and none could be launched yet.
    Unreachable,
    /// The running agent speaks an older protocol than this build.
    AgentOlder,
    /// The running agent speaks a newer protocol than this build.
    AgentNewer,
}

struct Link {
    status: LinkStatus,
    client: Option<AgentClient>,
    snapshot: Option<AgentSnapshot>,
}

/// Shared link state, managed by Tauri.
pub struct AgentLink(Mutex<Link>);

impl Default for AgentLink {
    fn default() -> Self {
        Self(Mutex::new(Link {
            status: LinkStatus::Connecting,
            client: None,
            snapshot: None,
        }))
    }
}

impl AgentLink {
    fn with<T>(&self, f: impl FnOnce(&mut Link) -> T) -> T {
        f(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn status(&self) -> LinkStatus {
        self.with(|link| link.status)
    }

    pub fn snapshot(&self) -> Option<AgentSnapshot> {
        self.with(|link| link.snapshot.clone())
    }

    pub fn client(&self) -> Result<AgentClient, AppError> {
        self.with(|link| link.client.clone())
            .ok_or_else(AppError::agent_unavailable)
    }

    /// Drop the connection and record why. Returns whether anything changed.
    fn disconnect(&self, status: LinkStatus) -> bool {
        self.with(|link| {
            let changed = link.status != status || link.client.is_some();
            link.status = status;
            link.client = None;
            link.snapshot = None;
            changed
        })
    }
}

/// Keep the link up for the life of the app.
pub async fn run(app: AppHandle) {
    let mut failures = 0_u32;
    loop {
        match connect_as(ClientKind::Gui).await {
            Ok(client) => {
                failures = 0;
                info!("connected to the agent");
                observe(&app, client).await;
                publish_disconnect(&app, LinkStatus::Connecting);
            }
            Err(ConnectError::Skew(skew)) => {
                let status = match skew {
                    ProtocolSkew::AgentOlder { .. } => LinkStatus::AgentOlder,
                    ProtocolSkew::AgentNewer { .. } => LinkStatus::AgentNewer,
                };
                publish_disconnect(&app, status);
            }
            Err(error) => {
                if failures.is_multiple_of(ATTEMPTS_PER_SPAWN) {
                    info!(%error, "agent unreachable, launching it");
                    launch_agent();
                }
                failures = failures.saturating_add(1);
                // Leave a fresh launch a few seconds before calling it a failure.
                if failures > 5 {
                    publish_disconnect(&app, LinkStatus::Unreachable);
                }
            }
        }
        tokio::time::sleep(RETRY).await;
    }
}

async fn observe(app: &AppHandle, client: AgentClient) {
    let mut observer = Observer::state(client.clone());
    loop {
        match observer.next().await {
            Ok(Some(observation)) => {
                app.state::<AgentLink>().with(|link| {
                    link.status = LinkStatus::Connected;
                    link.client = Some(client.clone());
                    link.snapshot = Some(observation.snapshot);
                });
                notify(app);
            }
            Ok(None) => {}
            Err(error) => {
                warn!(%error, "lost the agent");
                return;
            }
        }
    }
}

fn publish_disconnect(app: &AppHandle, status: LinkStatus) {
    if app.state::<AgentLink>().disconnect(status) {
        notify(app);
    }
}

pub fn notify(app: &AppHandle) {
    if let Err(error) = app.emit(STATE_CHANGED, ()) {
        warn!(%error, "could not notify the web view");
    }
}

/// Start the agent, detached: it outlives this window by design.
fn launch_agent() {
    if STOPPED.load(Ordering::Relaxed) {
        return;
    }
    let path = match std::env::current_exe() {
        Ok(exe) => exe.with_file_name(AGENT),
        Err(error) => {
            warn!(%error, "could not locate the agent");
            return;
        }
    };
    match Command::new(&path).spawn() {
        Ok(_) => info!(path = %path.display(), "agent launched"),
        Err(error) => warn!(%error, path = %path.display(), "could not launch the agent"),
    }
}

/// Launch the agent unless it already answers.
pub async fn ensure_running() {
    if let Err(ConnectError::Skew(_)) | Ok(_) = connect_as(ClientKind::Gui).await {
        return;
    }
    launch_agent();
}

/// Stop the background programs, so that an update can replace them.
pub fn stop() {
    STOPPED.store(true, Ordering::Relaxed);
    end(&["/IM", AGENT]);
    std::thread::sleep(FAREWELL);
    end(&["/F", "/IM", AGENT, "/IM", OVERLAY]);
    // The servers that assistants started run the app's own file.
    let others = format!("PID ne {}", std::process::id());
    end(&["/F", "/IM", APP, "/FI", &others]);
}

fn end(args: &[&str]) {
    // Failing to find a program that already left is fine.
    let _ = Command::new("taskkill")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}
