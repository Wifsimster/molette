//! Watches whether the presentation remote's receiver is plugged in.

use tokio::sync::mpsc;
use tracing::warn;

/// Reports the first state, then each change.
#[must_use]
pub fn spawn() -> mpsc::UnboundedReceiver<bool> {
    let (tx, rx) = mpsc::unbounded_channel();
    let mut last = None;
    let watching = molette_hook::watch_presenter(move |connected| {
        if last.replace(connected) == Some(connected) {
            return !tx.is_closed();
        }
        tx.send(connected).is_ok()
    });
    if let Err(error) = watching {
        warn!(%error, "could not watch the presentation remote: it keeps its own keys");
    }
    rx
}
