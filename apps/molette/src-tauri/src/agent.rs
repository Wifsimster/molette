//! The link to the OpenLogi agent: connect, observe, reconnect.
//!
//! Handshake and observation policy belong to `openlogi_ipc::client`; this
//! module only keeps the current client and snapshot and tells the web view
//! when either changes.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use openlogi_ipc::client::{ConnectError, Observer, ProtocolSkew, connect_as};
use openlogi_ipc::{AgentClient, AgentSnapshot, ClientKind};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tracing::{info, warn};

use crate::error::AppError;

/// Tells the web view to ask for the state again.
pub const STATE_CHANGED: &str = "state-changed";

const RETRY: Duration = Duration::from_secs(1);
/// Unreachable attempts between two launches of the agent binary.
const ATTEMPTS_PER_SPAWN: u32 = 15;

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
///
/// An installed OpenLogi wins over the bundled copy. The agent registers its
/// own path for launch at login, and opening Molette must not repoint an
/// existing installation.
fn launch_agent() {
    let Some(path) = agent_candidates().into_iter().find(|path| path.is_file()) else {
        warn!("no agent binary found");
        return;
    };
    match std::process::Command::new(&path).spawn() {
        Ok(_) => info!(path = %path.display(), "agent launched"),
        Err(error) => warn!(%error, path = %path.display(), "could not launch the agent"),
    }
}

fn agent_candidates() -> Vec<PathBuf> {
    let name = format!("openlogi-agent{}", std::env::consts::EXE_SUFFIX);
    let mut candidates = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("Programs/OpenLogi").join(&name));
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(PathBuf::from))
    {
        candidates.push(dir.join(&name));
    }
    candidates
}
