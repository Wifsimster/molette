//! The AULA F75 keyboard, through its 2.4 GHz receiver.
//!
//! Not a Logitech device, so neither the agent nor HID++ is involved.
//! The receiver exchanges 20-byte reports on a vendor collection:
//!
//! ```text
//! 13 | command | chunks | chunk index | length | 14 bytes | checksum
//! ```
//!
//! A question is one empty chunk; the answer carries the same command, over as
//! many chunks as it needs. The keyboard acknowledges each chunk written to it.
//! The community worked this protocol out, see `apps/molette/README.md`.
//!
//! # Safety of writes
//!
//! Every setting lives in one 128-byte block of permanent memory. A block
//! that did not come from the same keyboard over the same link has left one
//! unable to type until its firmware was reinstalled. So [`update`] only ever
//! sends back the block it has just read, twice and identically, with single
//! known bytes changed. Never build a block from anything else.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use hidapi::{DeviceInfo, HidApi, HidDevice};
use molette_core::paths;
use serde::{Deserialize, Serialize};

use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

const RECEIVER: (u16, u16) = (0x3554, 0xfa09);
const USAGE_PAGE: u16 = 0xff02;
/// Other brands ship the same receiver; this is how an F75 introduces itself.
const F75: u8 = 0xcd;

const REPORT: u8 = 0x13;
const FRAME: usize = 20;
const HEADER: usize = 5;
const CHUNK: usize = 14;
/// Set in a command or a chunk count when the keyboard refuses the message.
const REFUSED: u8 = 0x80;
const TIMEOUT: Duration = Duration::from_millis(600);
/// Chunks of one answer follow each other within a few milliseconds.
const QUIET_MS: i32 = 25;
const ATTEMPTS: u8 = 4;
/// The keyboard stops answering while it stores a block, for up to a second or
/// so. Reading it back is what tells whether it was kept.
const SETTLE: Duration = Duration::from_millis(400);
const READ_BACKS: u8 = 4;

const SET_BLOCK: u8 = 0x04;
const GET_MODEL: u8 = 0x05;
const GET_BLOCK: u8 = 0x44;
const GET_PALETTE: u8 = 0x49;
const GET_BATTERY: u8 = 0x4a;

/// Batteries last read, by receiver, for keyboards that have fallen asleep.
/// The lock also keeps conversations apart: two readers would steal each
/// other's frames.
static BUS: Mutex<Option<HashMap<String, KeyboardBattery>>> = Mutex::new(None);

#[derive(Debug, Serialize)]
pub struct KeyboardView {
    pub id: String,
    pub name: &'static str,
    /// Asleep or switched off otherwise.
    pub online: bool,
    pub battery: KeyboardBattery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct KeyboardBattery {
    /// Unknown while charging: the keyboard then always answers 100.
    pub percentage: Option<u8>,
    pub charging: bool,
}

/// A setting the current effect does not have is `None`.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardSettings {
    /// `0` when the lighting is off.
    pub effect: u8,
    pub brightness: Option<u8>,
    pub speed: Option<u8>,
    /// An index into `palette`, or [`MULTICOLOR`].
    pub color: Option<u8>,
    pub palette: Vec<[u8; 3]>,
    pub sleep_seconds: u16,
    #[serde(flatten)]
    pub switches: Switches,
}

/// The settings that are one byte each, with a few known values. One that the
/// keyboard holds another value for is `None`, and never written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Switches {
    /// Windows, Android, macOS.
    pub system: Option<u8>,
    pub win_lock: Option<u8>,
    /// Volume, lighting.
    pub knob: Option<u8>,
    /// How long a key must settle, in milliseconds less one.
    pub response: Option<u8>,
    /// Off, lit, breathing, static.
    pub side_light: Option<u8>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KeyboardChange {
    pub effect: Option<u8>,
    pub brightness: Option<u8>,
    pub speed: Option<u8>,
    pub color: Option<u8>,
    pub sleep_seconds: Option<u16>,
    #[serde(flatten)]
    pub switches: Switches,
}

fn protocol(message: &str) -> AppError {
    AppError::new("device_error", message)
}

// ── Commands ─────────────────────────────────────────────────────────────

/// Keeps other Molette processes out until dropped: an assistant's server runs
/// beside the app, and two writers would mix their chunks in one block.
fn exclusive() -> Result<File> {
    let failed = |error: String| AppError::new("internal", error);
    let folder = paths::data_dir().map_err(|error| failed(error.to_string()))?;
    let lock = || {
        fs::create_dir_all(&folder)?;
        let file = File::create(folder.join("keyboard.lock"))?;
        file.lock()?;
        Ok(file)
    };
    lock().map_err(|error: std::io::Error| failed(error.to_string()))
}

pub fn list() -> Result<Vec<KeyboardView>> {
    let mut bus = BUS.lock().unwrap_or_else(PoisonError::into_inner);
    let _alone = exclusive()?;
    let known = bus.get_or_insert_default();
    let api = HidApi::new()?;
    Ok(api
        .device_list()
        .filter(|info| is_receiver(info))
        .filter_map(|info| {
            let id = info.path().to_string_lossy().into_owned();
            let read = Receiver::open(info, &api)
                .and_then(|receiver| receiver.battery())
                .inspect_err(|error| tracing::debug!(?error, "keyboard battery unavailable"))
                .ok();
            if let Some(battery) = read {
                known.insert(id.clone(), battery);
            }
            Some(KeyboardView {
                battery: *known.get(&id)?,
                id,
                name: "AULA F75",
                online: read.is_some(),
            })
        })
        .collect())
}

pub fn settings(id: &str) -> Result<KeyboardSettings> {
    with_receiver(id, |receiver| {
        let block = receiver.block()?;
        Ok(block.settings(&receiver.ask(GET_PALETTE)?))
    })
}

pub fn update(id: &str, change: KeyboardChange) -> Result<()> {
    with_receiver(id, |receiver| {
        let current = receiver.block()?;
        if receiver.block()? != current {
            return Err(protocol("two reads of the settings disagree"));
        }
        let wanted = current.with(change)?;
        if wanted == current {
            return Ok(());
        }
        back_up(&current)?;
        receiver.write(SET_BLOCK, &wanted.0)?;
        receiver.confirm(&wanted)
    })
}

/// Keep the settings found before Molette's first write, once and for all.
fn back_up(block: &Block) -> Result<()> {
    let failed = |error: String| AppError::new("internal", error);
    let path = paths::data_dir()
        .map_err(|error| failed(error.to_string()))?
        .join("molette-f75-original.json");
    if path.exists() {
        return Ok(());
    }
    let json = serde_json::to_vec(&block.0[..]).map_err(|error| failed(error.to_string()))?;
    fs::write(path, json).map_err(|error| failed(error.to_string()))
}

fn is_receiver(info: &DeviceInfo) -> bool {
    (info.vendor_id(), info.product_id()) == RECEIVER && info.usage_page() == USAGE_PAGE
}

fn with_receiver<T>(id: &str, work: impl FnOnce(&Receiver) -> Result<T>) -> Result<T> {
    let _bus = BUS.lock().unwrap_or_else(PoisonError::into_inner);
    let _alone = exclusive()?;
    let api = HidApi::new()?;
    let info = api
        .device_list()
        .find(|info| is_receiver(info) && info.path().to_string_lossy() == id)
        .ok_or_else(AppError::device_not_found)?;
    work(&Receiver::open(info, &api)?)
}

// ── Settings block ───────────────────────────────────────────────────────

const BLOCK: usize = 128;
const SIGNATURE: [u8; 2] = [0x5a, 0xa5];
/// Set along with effect 21, in which each key shows its own painted color.
const IS_PAINTED: usize = 9;
const EFFECT: usize = 10;
const SLEEP: usize = 24;
/// Counted by the keyboard in half minutes.
const SLEEP_UNIT: u16 = 30;
const SLEEP_MAX: u8 = 40;
/// Where each of the [`Switches`] is, and its highest known value.
const SYSTEM: (usize, u8) = (27, 2);
const WIN_LOCK: (usize, u8) = (15, 1);
const KNOB: (usize, u8) = (26, 1);
const RESPONSE: (usize, u8) = (3, 4);
const SIDE_LIGHT: (usize, u8) = (18, 3);
/// Two bytes for each effect: brightness, then speed and color nibbles.
const EFFECT_OPTIONS: usize = 58;

/// The effects AULA's own software offers for this keyboard.
const EFFECTS: [u8; 14] = [1, 2, 3, 4, 5, 7, 8, 10, 11, 12, 13, 15, 16, 17];
const STATIC: u8 = 1;
/// Effects that draw their own colors.
const RAINBOWS: [u8; 4] = [3, 15, 16, 17];
const BRIGHTNESS_MAX: u8 = 9;
const SPEED_MAX: u8 = 4;
const COLORS: u8 = 7;
const MULTICOLOR: u8 = COLORS;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Block([u8; BLOCK]);

impl Block {
    fn parse(bytes: &[u8]) -> Option<Self> {
        let block: [u8; BLOCK] = bytes.try_into().ok()?;
        block.ends_with(&SIGNATURE).then_some(Self(block))
    }

    /// Where the current effect keeps its options, if Molette knows it.
    fn options(&self) -> Option<usize> {
        let effect = self.0[EFFECT];
        EFFECTS
            .contains(&effect)
            .then(|| EFFECT_OPTIONS + 2 * usize::from(effect - 1))
    }

    fn settings(&self, palette: &[u8]) -> KeyboardSettings {
        let effect = self.0[EFFECT];
        let options = self.options();
        let nibbles = options.map(|at| self.0[at + 1]);
        let colored = options.is_some() && !RAINBOWS.contains(&effect);
        KeyboardSettings {
            effect,
            brightness: options.map(|at| self.0[at]),
            speed: nibbles
                .filter(|_| effect != STATIC)
                .map(|nibbles| nibbles >> 4),
            color: nibbles.filter(|_| colored).map(|nibbles| nibbles & 0x0f),
            palette: if colored {
                palette_of(effect, palette)
            } else {
                Vec::new()
            },
            sleep_seconds: u16::from(self.0[SLEEP]) * SLEEP_UNIT,
            switches: Switches {
                system: self.switch(SYSTEM),
                win_lock: self.switch(WIN_LOCK),
                knob: self.switch(KNOB),
                response: self.switch(RESPONSE),
                side_light: self.switch(SIDE_LIGHT),
            },
        }
    }

    fn switch(&self, (at, max): (usize, u8)) -> Option<u8> {
        Some(self.0[at]).filter(|value| *value <= max)
    }

    /// The same block with only the changed settings' own bytes replaced.
    fn with(&self, change: KeyboardChange) -> Result<Self> {
        let mut next = self.clone();
        if let Some(effect) = change.effect {
            if effect != 0 && !EFFECTS.contains(&effect) {
                return Err(AppError::new("unsupported", "unknown effect"));
            }
            next.0[EFFECT] = effect;
            next.0[IS_PAINTED] = 0;
        }
        if let Some(seconds) = change.sleep_seconds {
            next.0[SLEEP] = u8::try_from(seconds / SLEEP_UNIT)
                .ok()
                .filter(|units| (1..=SLEEP_MAX).contains(units))
                .ok_or_else(|| AppError::new("unsupported", "sleep delay out of range"))?;
        }
        let switches = change.switches;
        for (switch, wanted) in [
            (SYSTEM, switches.system),
            (WIN_LOCK, switches.win_lock),
            (KNOB, switches.knob),
            (RESPONSE, switches.response),
            (SIDE_LIGHT, switches.side_light),
        ] {
            let Some(wanted) = wanted else { continue };
            if wanted > switch.1 || self.switch(switch).is_none() {
                return Err(AppError::new("unsupported", "unknown value"));
            }
            next.0[switch.0] = wanted;
        }
        if change.brightness.is_none() && change.speed.is_none() && change.color.is_none() {
            return Ok(next);
        }
        let at = next
            .options()
            .ok_or_else(|| AppError::new("unsupported", "this effect has no options"))?;
        if let Some(brightness) = change.brightness {
            next.0[at] = brightness.min(BRIGHTNESS_MAX);
        }
        if let Some(speed) = change.speed {
            next.0[at + 1] = speed.min(SPEED_MAX) << 4 | next.0[at + 1] & 0x0f;
        }
        if let Some(color) = change.color {
            next.0[at + 1] = next.0[at + 1] & 0xf0 | color.min(MULTICOLOR);
        }
        Ok(next)
    }
}

/// The table starts with a row for the keyboard, then holds one per effect.
fn palette_of(effect: u8, table: &[u8]) -> Vec<[u8; 3]> {
    let (colors, _) = table.as_chunks::<3>();
    let row = usize::from(COLORS);
    colors
        .iter()
        .skip(usize::from(effect) * row)
        .take(row)
        .copied()
        .collect()
}

// ── Conversation ─────────────────────────────────────────────────────────

struct Receiver {
    device: HidDevice,
}

impl Receiver {
    /// Fails unless an awake F75 answers behind the receiver.
    fn open(info: &DeviceInfo, api: &HidApi) -> Result<Self> {
        let receiver = Self {
            device: info.open_device(api)?,
        };
        match receiver.ask(GET_MODEL)?.get(5) {
            Some(&F75) => Ok(receiver),
            _ => Err(AppError::new("unsupported", "not an F75")),
        }
    }

    fn battery(&self) -> Result<KeyboardBattery> {
        parse_battery(&self.ask(GET_BATTERY)?).ok_or_else(|| protocol("bad battery reply"))
    }

    fn block(&self) -> Result<Block> {
        Block::parse(&self.ask(GET_BLOCK)?).ok_or_else(|| protocol("bad settings block"))
    }

    fn confirm(&self, wanted: &Block) -> Result<()> {
        let mut read = Err(AppError::device_not_found());
        for _ in 0..READ_BACKS {
            std::thread::sleep(SETTLE);
            read = self.block();
            if read.is_ok() {
                break;
            }
        }
        if read? == *wanted {
            Ok(())
        } else {
            Err(protocol("the keyboard did not keep the settings"))
        }
    }

    fn ask(&self, command: u8) -> Result<Vec<u8>> {
        retry(|| {
            self.drain()?;
            self.device.write(&frame(command, 1, 0, &[]))?;
            let deadline = Instant::now() + TIMEOUT;
            let mut parts = BTreeMap::new();
            // A lost chunk runs into the deadline; a repeated one is harmless.
            loop {
                let chunk = self.receive(command, deadline)?;
                parts.insert(chunk.index, chunk.payload().to_vec());
                if parts.len() >= usize::from(chunk.total) {
                    return Ok(parts.into_values().flatten().collect());
                }
            }
        })
    }

    /// Each chunk waits for the previous one's acknowledgement, except the
    /// last: storing the message may well swallow it.
    fn write(&self, command: u8, data: &[u8]) -> Result<()> {
        let chunks = data.chunks(CHUNK);
        let total = u8::try_from(chunks.len()).map_err(|_| protocol("message too long"))?;
        self.drain()?;
        for (index, chunk) in (0..total).zip(chunks) {
            let sent = frame(command, total, index, chunk);
            if index + 1 == total {
                self.device.write(&sent)?;
                break;
            }
            retry(|| {
                self.device.write(&sent)?;
                let deadline = Instant::now() + TIMEOUT;
                while self.receive(command, deadline)?.index != index {}
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Wait for the end of any late answer to an earlier question.
    fn drain(&self) -> Result<()> {
        while self.device.read_timeout(&mut [0; FRAME], QUIET_MS)? > 0 {}
        Ok(())
    }

    /// The next answer to `command`, past what the receiver sends on its own.
    fn receive(&self, command: u8, deadline: Instant) -> Result<Chunk> {
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let mut frame = [0; FRAME];
            let wait = i32::try_from(left.as_millis()).unwrap_or(i32::MAX);
            if self.device.read_timeout(&mut frame, wait)? == 0 {
                return Err(AppError::device_not_found());
            }
            match Chunk::parse(frame, command) {
                Some(chunk) if chunk.total & REFUSED != 0 => {
                    return Err(protocol("the keyboard refused the message"));
                }
                Some(chunk) => return Ok(chunk),
                None => {}
            }
        }
    }
}

/// The radio link loses frames now and then.
fn retry<T>(mut work: impl FnMut() -> Result<T>) -> Result<T> {
    let mut attempt = 1;
    loop {
        match work() {
            Err(_) if attempt < ATTEMPTS => attempt += 1,
            result => return result,
        }
    }
}

#[derive(Debug)]
struct Chunk {
    total: u8,
    index: u8,
    frame: [u8; FRAME],
}

impl Chunk {
    /// `None` for a damaged frame or one that answers something else.
    fn parse(frame: [u8; FRAME], command: u8) -> Option<Self> {
        let [REPORT, answered, total, index, ..] = frame else {
            return None;
        };
        let ours = answered & !REFUSED == command && frame[FRAME - 1] == checksum(&frame);
        ours.then_some(Self {
            // A refusal may be flagged on either byte.
            total: total | answered & REFUSED,
            index,
            frame,
        })
    }

    fn payload(&self) -> &[u8] {
        let length = usize::from(self.frame[HEADER - 1] & 0x0f).min(CHUNK);
        &self.frame[HEADER..HEADER + length]
    }
}

fn frame(command: u8, total: u8, index: u8, payload: &[u8]) -> [u8; FRAME] {
    let mut frame = [0; FRAME];
    frame[..4].copy_from_slice(&[REPORT, command, total, index]);
    frame[4] = u8::try_from(payload.len()).unwrap_or_default();
    frame[HEADER..HEADER + payload.len()].copy_from_slice(payload);
    frame[FRAME - 1] = checksum(&frame);
    frame
}

fn checksum(frame: &[u8; FRAME]) -> u8 {
    frame[..FRAME - 1]
        .iter()
        .fold(0, |sum, byte| sum.wrapping_add(*byte))
}

fn parse_battery(reply: &[u8]) -> Option<KeyboardBattery> {
    const CABLE: u8 = 0x10;
    match reply {
        [_, CABLE, ..] => Some(KeyboardBattery {
            percentage: None,
            charging: true,
        }),
        [percentage @ 0..=100, ..] => Some(KeyboardBattery {
            percentage: Some(*percentage),
            charging: false,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Static, brightness 5, speed 4, multicolor; sleeps after 5 minutes.
    fn block() -> Block {
        let mut bytes = [0xee; BLOCK];
        bytes[IS_PAINTED] = 0;
        bytes[EFFECT] = STATIC;
        bytes[SLEEP] = 10;
        bytes[EFFECT_OPTIONS..EFFECT_OPTIONS + 4].copy_from_slice(&[5, 0x47, 3, 0x21]);
        bytes[BLOCK - 2..].copy_from_slice(&SIGNATURE);
        Block(bytes)
    }

    fn changed(from: &Block, to: &Block) -> Vec<usize> {
        (0..BLOCK).filter(|at| from.0[*at] != to.0[*at]).collect()
    }

    #[test]
    fn frames_match_the_ones_seen_on_the_wire() {
        let sent = frame(SET_BLOCK, 10, 9, &SIGNATURE);
        assert_eq!(sent[..7], [0x13, 0x04, 0x0a, 0x09, 0x02, 0x5a, 0xa5]);
        let chunk = Chunk::parse(sent, SET_BLOCK).expect("a valid frame");
        assert_eq!((chunk.index, chunk.payload()), (9, &SIGNATURE[..]));
        assert!(Chunk::parse(sent, GET_BLOCK).is_none());
        let mut damaged = sent;
        damaged[6] ^= 1;
        assert!(Chunk::parse(damaged, SET_BLOCK).is_none());
    }

    #[test]
    fn a_change_touches_only_its_own_bytes() {
        let from = block();
        let apply = |change| from.with(change).map(|to| changed(&from, &to)).ok();
        let none = KeyboardChange::default();
        assert_eq!(apply(none), Some(vec![]));
        assert_eq!(
            apply(KeyboardChange {
                effect: Some(2),
                ..none
            }),
            Some(vec![EFFECT])
        );
        assert_eq!(
            apply(KeyboardChange {
                sleep_seconds: Some(600),
                ..none
            }),
            Some(vec![SLEEP])
        );
        assert_eq!(
            apply(KeyboardChange {
                brightness: Some(9),
                color: Some(2),
                ..none
            }),
            Some(vec![EFFECT_OPTIONS, EFFECT_OPTIONS + 1])
        );
        let mut from = from.clone();
        for (at, _) in [SYSTEM, WIN_LOCK, KNOB, RESPONSE, SIDE_LIGHT] {
            from.0[at] = 0;
        }
        let to = from.with(KeyboardChange {
            switches: Switches {
                system: Some(2),
                win_lock: Some(1),
                ..Switches::default()
            },
            ..none
        });
        assert_eq!(
            to.map(|to| changed(&from, &to)).ok(),
            Some(vec![WIN_LOCK.0, SYSTEM.0])
        );
        let apply = |change| from.with(change).map(|to| changed(&from, &to)).ok();
        // Options land on the effect chosen in the same change.
        assert_eq!(
            apply(KeyboardChange {
                effect: Some(2),
                speed: Some(4),
                ..none
            }),
            Some(vec![EFFECT, EFFECT_OPTIONS + 3])
        );
    }

    #[test]
    fn values_the_keyboard_does_not_know_are_never_written() {
        let none = KeyboardChange::default();
        for change in [
            KeyboardChange {
                effect: Some(9),
                ..none
            },
            KeyboardChange {
                effect: Some(21),
                ..none
            },
            KeyboardChange {
                sleep_seconds: Some(0),
                ..none
            },
            KeyboardChange {
                sleep_seconds: Some(9000),
                ..none
            },
            KeyboardChange {
                switches: Switches {
                    system: Some(3),
                    ..Switches::default()
                },
                ..none
            },
            // The block holds a value Molette does not know there.
            KeyboardChange {
                switches: Switches {
                    knob: Some(1),
                    ..Switches::default()
                },
                ..none
            },
            // Off has no options.
            KeyboardChange {
                effect: Some(0),
                speed: Some(1),
                ..none
            },
        ] {
            assert!(block().with(change).is_err(), "{change:?}");
        }
    }

    #[test]
    fn a_block_without_its_signature_is_refused() {
        assert_eq!(Block::parse(&block().0), Some(block()));
        assert_eq!(Block::parse(&[0; BLOCK]), None);
        assert_eq!(Block::parse(&SIGNATURE), None);
    }

    #[test]
    fn settings_show_only_what_the_effect_has() {
        let table: Vec<u8> = (0..=u8::MAX).collect();
        let shown = block().settings(&table);
        assert_eq!(
            (shown.brightness, shown.speed, shown.color),
            (Some(5), None, Some(MULTICOLOR))
        );
        assert_eq!(shown.palette.len(), 7);
        assert_eq!(shown.palette[0], [21, 22, 23]);
        assert_eq!(shown.sleep_seconds, 300);
    }

    #[test]
    fn the_battery_level_is_unknown_on_the_cable() {
        let read = |reply: &[u8]| parse_battery(reply).map(|b| (b.percentage, b.charging));
        assert_eq!(read(&[64, 1]), Some((Some(64), false)));
        assert_eq!(read(&[100, 0x10]), Some((None, true)));
        assert_eq!(read(&[200, 1]), None);
    }

    /// Reads a connected keyboard: `cargo test probe -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a keyboard"]
    #[expect(clippy::print_stdout, reason = "a diagnostic")]
    fn probe() {
        for keyboard in list().expect("HID enumeration") {
            println!("{keyboard:?}");
            println!("{:?}", settings(&keyboard.id));
            println!("{:02x?}", with_receiver(&keyboard.id, Receiver::block));
        }
    }
}
