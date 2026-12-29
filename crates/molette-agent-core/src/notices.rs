//! The notices the overlay shows: when the agent posts one, and how long it
//! stays.
//!
//! The agent owns a notice's whole life. It posts the notice, and the notice
//! ends when its time is up, so an overlay that starts or reconnects shows only
//! what is still current and never a toast it missed. Nothing runs a timer:
//! the long-poll that waits for a change also waits for the next notice to end,
//! and every read and every post first drops the notices whose time is up.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use molette_ipc::{Generation, Notice, NoticeKind, NoticeObservation, OBSERVE_HOLD};
use tokio::sync::watch;
use tokio::time::Instant;

/// How long a notice shows.
pub const NOTICE_LIFETIME: Duration = Duration::from_secs(8);

struct Posted {
    notice: Notice,
    ends: Instant,
}

/// What a republish does with the locale the observation carries.
enum Locale {
    /// Keep the one the last post set: an ending notice says nothing about it.
    Keep,
    /// Set the one a new post was made in (`None` follows the overlay host).
    Set(Option<String>),
}

/// The notices the overlay should be showing, and the cell it observes.
pub struct NoticeBoard {
    next_id: AtomicU64,
    posted: Mutex<Vec<Posted>>,
    published: watch::Sender<NoticeObservation>,
}

impl Default for NoticeBoard {
    fn default() -> Self {
        // Generation 1: 0 is the observer's "seen nothing" sentinel.
        let (published, _) = watch::channel(NoticeObservation {
            generation: 1,
            notices: Vec::new(),
            language: None,
        });
        Self {
            next_id: AtomicU64::new(1),
            posted: Mutex::new(Vec::new()),
            published,
        }
    }
}

impl NoticeBoard {
    /// Show `kind` for [`NOTICE_LIFETIME`], in the UI locale `language`
    /// (`None` follows the overlay host's system locale).
    pub fn post(&self, kind: NoticeKind, language: Option<String>) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let now = Instant::now();
        let mut posted = self.posted();
        // No overlay may be observing to end them, so a post drops what has
        // ended too: the list never grows past the notices still current.
        posted.retain(|posted| posted.ends > now);
        posted.push(Posted {
            notice: Notice { id, kind },
            ends: now + NOTICE_LIFETIME,
        });
        self.publish(&posted, Locale::Set(language));
    }

    /// Serve one [`Agent::observe_notices`](molette_ipc::Agent::observe_notices):
    /// answer once the notices differ from generation `since`, including when
    /// one ends, or with the unchanged notices after [`OBSERVE_HOLD`].
    pub async fn observe(&self, since: Generation) -> NoticeObservation {
        let hold_ends = Instant::now() + OBSERVE_HOLD;
        let mut rx = self.published.subscribe();
        loop {
            let now = Instant::now();
            let next_end = self.end_due(now);
            {
                let observed = rx.borrow_and_update();
                if observed.generation != since || now >= hold_ends {
                    return observed.clone();
                }
            }
            let wake = next_end.map_or(hold_ends, |end| end.min(hold_ends));
            // A change, a notice's end, or the end of the hold: look again.
            // The sender lives as long as `self`, so `changed` cannot fail.
            let _ = tokio::time::timeout_at(wake, rx.changed()).await;
        }
    }

    /// Drop the notices whose time is up at `now`, and say when the next of
    /// the rest ends.
    fn end_due(&self, now: Instant) -> Option<Instant> {
        let mut posted = self.posted();
        let before = posted.len();
        posted.retain(|posted| posted.ends > now);
        if posted.len() != before {
            self.publish(&posted, Locale::Keep);
        }
        posted.iter().map(|posted| posted.ends).min()
    }

    /// Republish the notices with the `locale` given.
    ///
    /// Every caller changes the list: a post adds a notice with a new id, and
    /// an end republishes only when a notice has gone.
    fn publish(&self, posted: &[Posted], locale: Locale) {
        let notices: Vec<Notice> = posted.iter().map(|posted| posted.notice.clone()).collect();
        self.published.send_modify(|observed| {
            if let Locale::Set(language) = locale {
                observed.language = language;
            }
            observed.notices = notices;
            observed.generation += 1;
        });
    }

    fn posted(&self) -> MutexGuard<'_, Vec<Posted>> {
        // A panic mid-update leaves at worst a notice that ends late.
        self.posted.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests;
