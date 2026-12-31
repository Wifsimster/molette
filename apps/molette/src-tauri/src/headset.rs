//! Headsets, which the agent does not drive. Those on Bluetooth come from
//! `bluetooth.rs`; the rest of this file is about Lightspeed.
//!
//! The PRO X 2 receiver does not speak HID++. It exchanges 64-byte frames on
//! report `0x51` of a vendor collection:
//!
//! ```text
//! 51 | length | flags | feature index | function + software id | parameters
//! ```
//!
//! The receiver answers for itself. The headset sits behind the receiver's
//! bridge feature, which wraps the same kind of message: the receiver first
//! acknowledges it, then forwards the headset's answer as an event.
//!
//! The headset stores these settings itself, so nothing goes in `config.toml`.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use hidapi::{HidApi, HidDevice, HidError};
use serde::Serialize;

use crate::bluetooth::{self, Bluetooth, Kind};
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

const LOGITECH: u16 = 0x046d;
const USAGE_PAGE: u16 = 0xffa0;
/// Receivers known to frame their messages this way.
const MODELS: [(u16, &str); 1] = [(0x0af7, "PRO X 2 LIGHTSPEED")];

const REPORT: u8 = 0x51;
const FRAME: usize = 64;
/// Report id, length and flags.
const HEADER: usize = 3;
/// Marks our requests, so G HUB's traffic on the same receiver is not ours.
const SOFTWARE_ID: u8 = 0x0b;
const TIMEOUT: Duration = Duration::from_millis(1500);

const ROOT: u8 = 0;
const REFUSED: u8 = 0xff;
/// The bridge function that carries a message, and the event that answers it.
const BRIDGE_MESSAGE: u8 = 1;

const BRIDGE: u16 = 0x0003;
const BATTERY: u16 = 0x0104;
const AUTO_SLEEP: u16 = 0x0108;
const SIDETONE: u16 = 0x0604;

pub const SIDETONE_MAX: u8 = 100;

/// One conversation at a time: two readers would steal each other's frames.
static BUS: Mutex<()> = Mutex::new(());

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeadsetView {
    pub id: String,
    pub name: String,
    /// The model's id in the image cache.
    pub model: String,
    /// `None` while the headset is switched off.
    pub battery: Option<HeadsetBattery>,
    pub bluetooth: bool,
    /// Whether it is switched on, and connected.
    pub online: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct HeadsetBattery {
    pub percentage: u8,
    pub charging: bool,
    /// Done charging and still on the cable, which can happen below 100 %.
    pub full: bool,
}

/// Everything the page shows. A setting the model lacks is `None`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeadsetSettings {
    pub sidetone: Option<u8>,
    /// Minutes before the idle headset switches off, `0` for never.
    pub sleep_minutes: Option<u8>,
}

impl From<HidError> for AppError {
    fn from(error: HidError) -> Self {
        Self::new("device_error", error.to_string())
    }
}

fn protocol(message: &str) -> AppError {
    AppError::new("device_error", message)
}

// ── Commands ─────────────────────────────────────────────────────────────

pub fn list() -> Result<Vec<HeadsetView>> {
    let paired = bluetooth::list(Kind::Headset);
    let mut headsets = match lightspeed() {
        // One family that cannot be read does not hide the other.
        Err(error) if !paired.is_empty() => {
            tracing::warn!(?error, "could not list the Lightspeed headsets");
            Vec::new()
        }
        listed => listed?,
    };
    headsets.extend(paired.into_iter().map(HeadsetView::from));
    Ok(headsets)
}

impl From<Bluetooth> for HeadsetView {
    fn from(device: Bluetooth) -> Self {
        Self {
            model: device.id.clone(),
            id: device.id,
            name: device.name,
            bluetooth: true,
            online: device.online,
            battery: device.battery,
        }
    }
}

fn lightspeed() -> Result<Vec<HeadsetView>> {
    let _bus = BUS.lock().unwrap_or_else(PoisonError::into_inner);
    let api = HidApi::new()?;
    Ok(api
        .device_list()
        .filter(|info| info.vendor_id() == LOGITECH && info.usage_page() == USAGE_PAGE)
        .filter_map(|info| {
            let (model, name) = MODELS.iter().find(|(id, _)| *id == info.product_id())?;
            let battery = info
                .open_device(&api)
                .map_err(AppError::from)
                .and_then(|device| Receiver::new(&device)?.battery())
                .inspect_err(|error| tracing::debug!(?error, "headset battery unavailable"))
                .ok();
            Some(HeadsetView {
                id: info.path().to_string_lossy().into_owned(),
                name: (*name).to_owned(),
                bluetooth: false,
                online: battery.is_some(),
                model: format!("{model:04x}"),
                battery,
            })
        })
        .collect())
}

pub fn settings(id: &str) -> Result<HeadsetSettings> {
    if bluetooth::owns(id) {
        return Ok(HeadsetSettings {
            sidetone: None,
            sleep_minutes: None,
        });
    }
    with_receiver(id, |receiver| {
        Ok(HeadsetSettings {
            sidetone: optional(receiver.sidetone())?.map(|sidetone| sidetone.level),
            sleep_minutes: optional(receiver.ask(AUTO_SLEEP, 0, &[]))?
                .and_then(|reply| reply.first().copied()),
        })
    })
}

pub fn set_sidetone(id: &str, level: u8) -> Result<()> {
    with_receiver(id, |receiver| {
        let params = receiver.sidetone()?.with_level(level.min(SIDETONE_MAX));
        receiver.ask(SIDETONE, 1, &params).map(drop)
    })
}

pub fn set_sleep(id: &str, minutes: u8) -> Result<()> {
    with_receiver(id, |receiver| {
        // Some models keep more timers in the same record; hand them back.
        let mut record = receiver.ask(AUTO_SLEEP, 0, &[])?;
        *record
            .first_mut()
            .ok_or_else(|| protocol("empty auto-sleep reply"))? = minutes;
        receiver.ask(AUTO_SLEEP, 1, &record).map(drop)
    })
}

fn with_receiver<T>(id: &str, work: impl FnOnce(&Receiver<'_>) -> Result<T>) -> Result<T> {
    if bluetooth::owns(id) {
        return Err(AppError::new(
            "unsupported",
            "a Bluetooth headset does not offer this setting",
        ));
    }
    let _bus = BUS.lock().unwrap_or_else(PoisonError::into_inner);
    let api = HidApi::new()?;
    let known = api
        .device_list()
        .find(|info| {
            info.path().to_string_lossy() == id
                && info.vendor_id() == LOGITECH
                && info.usage_page() == USAGE_PAGE
        })
        .ok_or_else(AppError::device_not_found)?;
    let device = known.open_device(&api)?;
    work(&Receiver::new(&device)?)
}

fn optional<T>(result: Result<T>) -> Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.code == "unsupported" => Ok(None),
        Err(error) => Err(error),
    }
}

// ── Conversation ─────────────────────────────────────────────────────────

struct Receiver<'a> {
    device: &'a HidDevice,
    bridge: u8,
}

impl<'a> Receiver<'a> {
    fn new(device: &'a HidDevice) -> Result<Self> {
        let mut receiver = Self { device, bridge: 0 };
        let reply = receiver.direct(ROOT, 0, &BRIDGE.to_be_bytes())?;
        receiver.bridge = index_of(&reply)?;
        Ok(receiver)
    }

    /// Ask the receiver itself.
    fn direct(&self, feature: u8, function: u8, params: &[u8]) -> Result<Vec<u8>> {
        let mut message = vec![feature, call(function)];
        message.extend_from_slice(params);
        self.send(&message)?;
        self.receive(|payload| direct_reply(payload, feature, call(function)))
    }

    /// Ask the headset for one of its features.
    fn ask(&self, feature: u16, function: u8, params: &[u8]) -> Result<Vec<u8>> {
        if !self.headset_connected()? {
            return Err(AppError::device_not_found());
        }
        let index = index_of(&self.bridged(ROOT, 0, &feature.to_be_bytes())?)?;
        self.bridged(index, function, params)
    }

    /// The bridge's status is `[_, _, connected headsets (u16), _]`.
    fn headset_connected(&self) -> Result<bool> {
        let status = self.direct(self.bridge, 0, &[])?;
        Ok(!matches!(status.get(2..4), Some([0, 0])))
    }

    fn bridged(&self, feature: u8, function: u8, params: &[u8]) -> Result<Vec<u8>> {
        let mut inner = vec![0, feature, call(function)];
        inner.extend_from_slice(params);
        let length = u16::try_from(inner.len()).map_err(|_| protocol("message too long"))?;
        let mut message = vec![self.bridge, call(BRIDGE_MESSAGE)];
        message.extend(length.to_be_bytes());
        message.append(&mut inner);
        self.send(&message)?;
        self.receive(|payload| bridged_reply(payload, self.bridge, feature, call(function)))
    }

    fn send(&self, message: &[u8]) -> Result<()> {
        for frame in frames(message) {
            self.device.write(&frame)?;
        }
        Ok(())
    }

    /// Read until `accept` recognises the answer among events and replies to
    /// other software.
    fn receive(&self, accept: impl Fn(&[u8]) -> Option<Result<Vec<u8>>>) -> Result<Vec<u8>> {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let mut frame = [0; FRAME];
            let wait = i32::try_from(left.as_millis()).unwrap_or(i32::MAX);
            let read = self.device.read_timeout(&mut frame, wait)?;
            if read == 0 {
                return Err(AppError::new("device_not_found", "the headset is silent"));
            }
            if let Some(reply) = payload(&frame[..read]).and_then(&accept) {
                return reply;
            }
        }
    }

    // ── Features ─────────────────────────────────────────────────────────

    fn battery(&self) -> Result<HeadsetBattery> {
        parse_battery(&self.ask(BATTERY, 0, &[])?).ok_or_else(|| protocol("bad battery reply"))
    }

    fn sidetone(&self) -> Result<Sidetone> {
        Sidetone::parse(&self.ask(SIDETONE, 0, &[])?).ok_or_else(|| protocol("bad sidetone reply"))
    }
}

/// Function in the high nibble, caller in the low one.
const fn call(function: u8) -> u8 {
    function << 4 | SOFTWARE_ID
}

/// `Root.getFeature` answers `[index, ..]`, with `0` for an absent feature.
fn index_of(reply: &[u8]) -> Result<u8> {
    match reply.first() {
        Some(0) | None => Err(AppError::new("unsupported", "feature absent")),
        Some(index) => Ok(*index),
    }
}

/// Split a message into frames. The flags carry the fragment's number and
/// whether another one follows.
fn frames(message: &[u8]) -> Vec<[u8; FRAME]> {
    let chunks: Vec<&[u8]> = message.chunks(FRAME - HEADER - 1).collect();
    let last = chunks.len().saturating_sub(1);
    chunks
        .iter()
        .zip(0u8..)
        .map(|(chunk, number)| {
            let mut frame = [0; FRAME];
            frame[0] = REPORT;
            // Counts the flags byte too; a chunk is at most 60 bytes.
            frame[1] = u8::try_from(chunk.len() + 1).unwrap_or(u8::MAX);
            frame[2] = number << 1 | u8::from(usize::from(number) < last);
            frame[HEADER..HEADER + chunk.len()].copy_from_slice(chunk);
            frame
        })
        .collect()
}

fn payload(frame: &[u8]) -> Option<&[u8]> {
    let [REPORT, length, _flags, ..] = frame else {
        return None;
    };
    frame.get(HEADER..2 + usize::from(*length))
}

fn direct_reply(payload: &[u8], feature: u8, call: u8) -> Option<Result<Vec<u8>>> {
    match payload {
        [REFUSED, f, c, ..] if (*f, *c) == (feature, call) => {
            Some(Err(protocol("the receiver refused the request")))
        }
        [f, c, params @ ..] if (*f, *c) == (feature, call) => Some(Ok(params.to_vec())),
        _ => None,
    }
}

fn bridged_reply(payload: &[u8], bridge: u8, feature: u8, called: u8) -> Option<Result<Vec<u8>>> {
    const ANSWER: u8 = BRIDGE_MESSAGE << 4;
    match payload {
        [REFUSED, b, c, ..] if (*b, *c) == (bridge, call(BRIDGE_MESSAGE)) => {
            Some(Err(AppError::device_not_found()))
        }
        [b, ANSWER, _, _, 0, inner @ ..] if *b == bridge => direct_reply(inner, feature, called),
        _ => None,
    }
}

// ── Records ──────────────────────────────────────────────────────────────

fn parse_battery(reply: &[u8]) -> Option<HeadsetBattery> {
    match reply {
        [percentage @ 0..=100, _, state, ..] => Some(HeadsetBattery {
            percentage: *percentage,
            charging: matches!(state, 1 | 2),
            full: *state == 3,
        }),
        _ => None,
    }
}

/// `[microphones, id, level]`, or `[microphones, id, _, level]` in version 2.
#[derive(Debug, PartialEq, Eq)]
struct Sidetone {
    microphone: u8,
    has_extra: bool,
    level: u8,
}

impl Sidetone {
    fn parse(reply: &[u8]) -> Option<Self> {
        let (microphone, has_extra, level) = match reply {
            [_, microphone, _, level, ..] => (*microphone, true, *level),
            [_, microphone, level] => (*microphone, false, *level),
            _ => return None,
        };
        Some(Self {
            microphone,
            has_extra,
            level,
        })
    }

    fn with_level(&self, level: u8) -> Vec<u8> {
        if self.has_extra {
            vec![self.microphone, 0xff, level]
        } else {
            vec![self.microphone, level]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_message_fits_one_frame() {
        let sent = frames(&[0, call(0), 0, 3]);
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0][..7], [0x51, 5, 0, 0, 0x0b, 0, 3]);
        assert_eq!(payload(&sent[0]), Some(&[0, 0x0b, 0, 3][..]));
    }

    #[test]
    fn a_long_message_is_numbered_and_marked_until_its_end() {
        let message: Vec<u8> = (0..150).collect();
        let sent = frames(&message);
        let flags: Vec<u8> = sent.iter().map(|frame| frame[2]).collect();
        assert_eq!(flags, [0b001, 0b011, 0b100]);
        let joined: Vec<u8> = sent
            .iter()
            .filter_map(|f| payload(f))
            .flatten()
            .copied()
            .collect();
        assert_eq!(joined, message);
    }

    #[test]
    fn only_the_answer_to_our_own_question_is_accepted() {
        let answer = |software: u8| [4, 0x10, 0, 6, 0, 7, software, 95, 95, 0];
        let ours = bridged_reply(&answer(call(0)), 4, 7, call(0));
        assert_eq!(
            ours.and_then(std::result::Result::ok),
            Some(vec![95, 95, 0])
        );
        assert!(bridged_reply(&answer(0x01), 4, 7, call(0)).is_none());
        // The receiver's acknowledgement comes first and is not the answer.
        assert!(bridged_reply(&[4, call(1), 0, 0], 4, 7, call(0)).is_none());
    }

    #[test]
    fn the_battery_reply_carries_level_and_charge() {
        let read = |reply: &[u8]| parse_battery(reply).map(|b| (b.percentage, b.charging, b.full));
        assert_eq!(read(&[50, 50, 0]), Some((50, false, false)));
        assert_eq!(read(&[80, 80, 2]), Some((80, true, false)));
        // As a PRO X 2 answers once its charge is over.
        assert_eq!(read(&[97, 97, 3]), Some((97, false, true)));
        assert_eq!(read(&[200, 0, 0]), None);
    }

    /// Reads a connected headset: `cargo test probe -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a headset"]
    #[expect(clippy::print_stdout, reason = "a diagnostic")]
    fn probe() {
        for headset in list().expect("HID enumeration") {
            println!("{headset:?}");
            println!("{:?}", settings(&headset.id));
        }
    }
}
