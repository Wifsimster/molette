use std::time::Duration;

use molette_core::device::{BatteryInfo, BatteryLevel, BatteryStatus, DeviceKind};
use molette_ipc::{NoticeKind, OBSERVE_HOLD};

use super::{NOTICE_LIFETIME, NoticeBoard};

fn low_battery(name: &str) -> NoticeKind {
    NoticeKind::LowBattery {
        name: Some(name.to_owned()),
        kind: DeviceKind::Mouse,
        battery: BatteryInfo {
            percentage: Some(15),
            level: BatteryLevel::Low,
            status: BatteryStatus::Discharging,
        },
    }
}

#[tokio::test(start_paused = true)]
async fn a_posted_notice_is_observed_with_its_locale() {
    let board = NoticeBoard::default();
    let empty = board.observe(0).await;
    assert!(empty.notices.is_empty());

    board.post(low_battery("MX"), Some("de".to_owned()));
    let observed = board.observe(empty.generation).await;
    assert_eq!(observed.notices.len(), 1);
    assert_eq!(observed.notices[0].kind, low_battery("MX"));
    assert_eq!(observed.language.as_deref(), Some("de"));
    assert!(observed.generation > empty.generation);
}

#[tokio::test(start_paused = true)]
async fn a_long_poll_wakes_when_a_notice_is_posted() {
    let board = std::sync::Arc::new(NoticeBoard::default());
    let since = board.observe(0).await.generation;
    let started = tokio::time::Instant::now();
    let waiting = tokio::spawn({
        let board = std::sync::Arc::clone(&board);
        async move { board.observe(since).await }
    });
    tokio::time::sleep(Duration::from_secs(1)).await;
    board.post(low_battery("MX"), None);
    let observed = waiting.await.expect("observer task");
    assert_eq!(observed.notices.len(), 1);
    assert_eq!(
        started.elapsed(),
        Duration::from_secs(1),
        "the post answered the poll, not the hold"
    );
}

#[tokio::test(start_paused = true)]
async fn a_notice_ends_when_its_time_is_up_and_wakes_the_poll() {
    let board = NoticeBoard::default();
    board.post(low_battery("MX"), None);
    let shown = board.observe(0).await;
    assert_eq!(shown.notices.len(), 1);

    let started = tokio::time::Instant::now();
    let ended = board.observe(shown.generation).await;
    assert!(ended.notices.is_empty());
    assert!(ended.generation > shown.generation);
    assert_eq!(started.elapsed(), NOTICE_LIFETIME);
}

#[tokio::test(start_paused = true)]
async fn an_overlay_that_connects_late_sees_no_ended_notice() {
    let board = NoticeBoard::default();
    board.post(low_battery("MX"), None);
    tokio::time::advance(NOTICE_LIFETIME).await;
    assert!(board.observe(0).await.notices.is_empty());
}

#[tokio::test(start_paused = true)]
async fn notices_end_one_by_one_oldest_first() {
    let board = NoticeBoard::default();
    board.post(low_battery("first"), Some("de".to_owned()));
    tokio::time::advance(Duration::from_secs(3)).await;
    board.post(low_battery("second"), Some("de".to_owned()));
    let both = board.observe(0).await;
    assert_eq!(both.notices.len(), 2);
    assert_eq!(both.notices[0].kind, low_battery("first"));
    assert!(both.notices[0].id < both.notices[1].id);

    let one = board.observe(both.generation).await;
    assert_eq!(one.notices.len(), 1);
    assert_eq!(one.notices[0].kind, low_battery("second"));
    assert_eq!(one.notices[0].id, both.notices[1].id);
    assert_eq!(
        one.language.as_deref(),
        Some("de"),
        "an ending notice keeps the locale the rest were posted in"
    );
}

#[tokio::test(start_paused = true)]
async fn a_new_overlay_is_answered_at_once() {
    // An overlay that starts or reconnects asks from generation 0, and must
    // learn at once what is showing instead of waiting out the hold.
    let board = NoticeBoard::default();
    let started = tokio::time::Instant::now();
    let first = board.observe(0).await;
    assert!(first.notices.is_empty());
    assert_eq!(started.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn an_unobserved_board_keeps_only_current_notices() {
    // With no overlay running, nothing reads the board: only a post can drop
    // what has ended.
    let board = NoticeBoard::default();
    board.post(low_battery("first"), None);
    tokio::time::advance(NOTICE_LIFETIME).await;
    board.post(low_battery("second"), None);
    let published = board.published.borrow();
    assert_eq!(published.notices.len(), 1);
    assert_eq!(published.notices[0].kind, low_battery("second"));
}

#[tokio::test(start_paused = true)]
async fn ending_drops_the_notices_whose_time_is_up_and_names_the_next_end() {
    let board = NoticeBoard::default();
    let first_posted = tokio::time::Instant::now();
    board.post(low_battery("first"), None);
    tokio::time::advance(Duration::from_secs(3)).await;
    board.post(low_battery("second"), None);
    let second_ends = first_posted + Duration::from_secs(3) + NOTICE_LIFETIME;

    assert_eq!(
        board.end_due(first_posted + NOTICE_LIFETIME),
        Some(second_ends)
    );
    let published = board.published.borrow();
    assert_eq!(published.notices.len(), 1);
    assert_eq!(published.notices[0].kind, low_battery("second"));
}

#[tokio::test(start_paused = true)]
async fn an_unchanged_board_answers_after_the_hold() {
    let board = NoticeBoard::default();
    let since = board.observe(0).await.generation;
    let started = tokio::time::Instant::now();
    let unchanged = board.observe(since).await;
    assert_eq!(unchanged.generation, since);
    assert_eq!(started.elapsed(), OBSERVE_HOLD);
}
