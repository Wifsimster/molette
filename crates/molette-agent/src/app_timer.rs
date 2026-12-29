//! Runs the app next to the agent every fifteen minutes, in the background, to
//! look for updates and low batteries.
//!
//! The app does the work, without a window unless one is already open. The agent
//! only keeps the time, because it is the program that always runs.

use std::process::Command;
use std::time::Duration;

use tracing::{debug, warn};

const PERIOD: Duration = Duration::from_mins(15);
/// Leaves the session, or the installation that just finished, time to settle.
const FIRST: Duration = Duration::from_mins(1);

pub fn spawn() {
    let app = match std::env::current_exe() {
        Ok(exe) => exe.with_file_name("molette.exe"),
        Err(error) => {
            warn!(%error, "could not locate the app; it will not run in the background");
            return;
        }
    };
    let timer = std::thread::Builder::new()
        .name("molette-app-timer".into())
        .spawn(move || {
            std::thread::sleep(FIRST);
            loop {
                match Command::new(&app).arg("--background").spawn() {
                    Ok(_) => debug!("ran the app in the background"),
                    Err(error) => warn!(%error, "could not run the app in the background"),
                }
                std::thread::sleep(PERIOD);
            }
        });
    if let Err(error) = timer {
        warn!(%error, "could not start the app timer");
    }
}
