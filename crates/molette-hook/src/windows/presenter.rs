//! The receiver of the Norwii N76 presentation remote: whether it is plugged
//! in, and which of its volume buttons is down.
//!
//! The front buttons type on the receiver's keyboard collection, which Windows
//! keeps to itself. The volume buttons use a consumer collection anyone may
//! read, and its report comes a fraction of a millisecond before the key it
//! becomes. That is what tells the remote's volume keys from the others:
//!
//! ```text
//! 01 | buttons: 20 volume up, 40 volume down | 00 00 00
//! ```
#![expect(unsafe_code, reason = "the raw input device list is a Win32 C API")]

use std::fs::{File, OpenOptions};
use std::io::{self, Read as _};
use std::os::windows::ffi::OsStringExt as _;
use std::os::windows::fs::OpenOptionsExt as _;
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use molette_core::config::{PRESENTER_RECEIVER, PresenterButton};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_VOLUME_DOWN, VK_VOLUME_UP};
use windows_sys::Win32::UI::Input::{
    GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RID_DEVICE_INFO,
    RIDI_DEVICEINFO, RIDI_DEVICENAME, RIM_TYPEHID,
};

/// How long an unplugged receiver takes to be noticed again.
const RESCAN: Duration = Duration::from_secs(3);
/// How long a volume key is held back for its report, in the rare case where
/// it comes first. Only with the receiver plugged in.
const LATE_REPORT: Duration = Duration::from_millis(8);
/// How long after a release the key that ends the press is still the remote's.
const RECENT_RELEASE: Duration = Duration::from_millis(30);

const CONSUMER_CONTROL: (u16, u16) = (0x0c, 0x01);
const REPORT: u8 = 0x01;
const VOLUME_UP: u8 = 0x20;
const VOLUME_DOWN: u8 = 0x40;
/// More than any report of the collection; a read returns one at a time.
const BUFFER: usize = 64;

/// What the raw input calls return for a failure.
const FAILED: u32 = u32::MAX;

static VOLUME: Mutex<Volume> = Mutex::new(Volume::UNPLUGGED);
static REPORTED: Condvar = Condvar::new();

struct Volume {
    /// Whether the reports are being read.
    listening: bool,
    /// The buttons down, as in the report.
    down: u8,
    released: Option<(u8, Instant)>,
}

impl Volume {
    const UNPLUGGED: Self = Self {
        listening: false,
        down: 0,
        released: None,
    };

    fn report(&mut self, down: u8, now: Instant) {
        let released = self.down & !down;
        if released != 0 {
            self.released = Some((released, now));
        }
        self.down = down;
    }

    /// Whether the remote accounts for this edge of `button`'s key.
    fn explains(&self, button: u8, pressed: bool, now: Instant) -> bool {
        if pressed {
            return self.down & button != 0;
        }
        self.released.is_some_and(|(released, at)| {
            released & button != 0 && now.duration_since(at) < RECENT_RELEASE
        })
    }
}

/// The remote's button behind a volume key, or `None` when another device sent
/// it. Called from the keyboard hook, which it never holds for more than
/// [`LATE_REPORT`].
pub(super) fn volume_button(vk: u16, pressed: bool) -> Option<PresenterButton> {
    let (bit, button) = match vk {
        VK_VOLUME_UP => (VOLUME_UP, PresenterButton::VolumeUp),
        VK_VOLUME_DOWN => (VOLUME_DOWN, PresenterButton::VolumeDown),
        _ => return None,
    };
    let volume = VOLUME.lock().unwrap_or_else(PoisonError::into_inner);
    let (volume, _) = REPORTED
        .wait_timeout_while(volume, LATE_REPORT, |volume| {
            volume.listening && !volume.explains(bit, pressed, Instant::now())
        })
        .unwrap_or_else(PoisonError::into_inner);
    volume
        .explains(bit, pressed, Instant::now())
        .then_some(button)
}

/// Follow the receiver on its own thread. `on_state` hears whether it is
/// plugged in, again at least at each change, until it returns `false`.
pub(crate) fn watch(mut on_state: impl FnMut(bool) -> bool + Send + 'static) -> io::Result<()> {
    thread::Builder::new()
        .name("molette-presenter".into())
        .spawn(move || {
            loop {
                let receiver = consumer_collection();
                if !on_state(receiver.is_some()) {
                    return;
                }
                if let Some(path) = receiver {
                    // Ends when the receiver is unplugged.
                    if let Err(error) = listen(&path) {
                        tracing::debug!(%error, "presentation remote no longer read");
                    }
                    *VOLUME.lock().unwrap_or_else(PoisonError::into_inner) = Volume::UNPLUGGED;
                }
                thread::sleep(RESCAN);
            }
        })
        .map(drop)
}

fn listen(path: &PathBuf) -> io::Result<()> {
    const SHARE_READ_WRITE: u32 = 3;
    let mut receiver: File = OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ_WRITE)
        .open(path)?;
    VOLUME
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .listening = true;
    let mut report = [0; BUFFER];
    loop {
        let length = receiver.read(&mut report)?;
        if let [REPORT, down, ..] = report[..length] {
            VOLUME
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .report(down, Instant::now());
            REPORTED.notify_all();
        }
    }
}

// ── Finding the receiver ─────────────────────────────────────────────────

fn consumer_collection() -> Option<PathBuf> {
    let (vendor, product) = PRESENTER_RECEIVER;
    devices()
        .into_iter()
        .filter(|device| device.dwType == RIM_TYPEHID)
        .find(|device| {
            hid_info(device.hDevice).is_some_and(|hid| {
                (hid.dwVendorId, hid.dwProductId) == (vendor.into(), product.into())
                    && (hid.usUsagePage, hid.usUsage) == CONSUMER_CONTROL
            })
        })
        .and_then(|device| path(device.hDevice))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a Win32 structure of a few dozen bytes"
)]
const fn size<T>() -> u32 {
    size_of::<T>() as u32
}

fn devices() -> Vec<RAWINPUTDEVICELIST> {
    let entry = size::<RAWINPUTDEVICELIST>();
    let mut count = 0;
    // SAFETY: a null list asks for the number of devices, written to `count`.
    if unsafe { GetRawInputDeviceList(std::ptr::null_mut(), &raw mut count, entry) } == FAILED {
        return Vec::new();
    }
    let mut list = vec![RAWINPUTDEVICELIST::default(); count as usize];
    // SAFETY: `list` holds `count` writable entries of the size passed.
    let written = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &raw mut count, entry) };
    // A device plugged in between the two calls fails the second one; the next
    // reading sees it.
    list.truncate(if written == FAILED {
        0
    } else {
        written as usize
    });
    list
}

fn hid_info(device: HANDLE) -> Option<windows_sys::Win32::UI::Input::RID_DEVICE_INFO_HID> {
    let mut length = size::<RID_DEVICE_INFO>();
    let mut info = RID_DEVICE_INFO {
        cbSize: length,
        ..RID_DEVICE_INFO::default()
    };
    // SAFETY: `info` is a writable structure of `length` bytes with its own
    // size set, as RIDI_DEVICEINFO requires.
    let read = unsafe {
        GetRawInputDeviceInfoW(
            device,
            RIDI_DEVICEINFO,
            (&raw mut info).cast(),
            &raw mut length,
        )
    };
    if read == FAILED || info.dwType != RIM_TYPEHID {
        return None;
    }
    // SAFETY: `dwType` says that the union holds the HID description.
    Some(unsafe { info.Anonymous.hid })
}

fn path(device: HANDLE) -> Option<PathBuf> {
    let mut length = 0;
    // SAFETY: a null buffer asks for the length of the name, in characters.
    let asked = unsafe {
        GetRawInputDeviceInfoW(
            device,
            RIDI_DEVICENAME,
            std::ptr::null_mut(),
            &raw mut length,
        )
    };
    if asked == FAILED {
        return None;
    }
    let mut name = vec![0_u16; length as usize];
    // SAFETY: `name` holds the `length` characters passed.
    let read = unsafe {
        GetRawInputDeviceInfoW(
            device,
            RIDI_DEVICENAME,
            name.as_mut_ptr().cast(),
            &raw mut length,
        )
    };
    if read == FAILED {
        return None;
    }
    let end = name.iter().position(|&unit| unit == 0)?;
    Some(std::ffi::OsString::from_wide(&name[..end]).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The order seen on the real remote: report, key, report, key.
    #[test]
    fn a_press_and_its_release_are_the_remotes() {
        let start = Instant::now();
        let mut volume = Volume::UNPLUGGED;
        assert!(!volume.explains(VOLUME_UP, true, start));

        volume.report(VOLUME_UP, start);
        assert!(volume.explains(VOLUME_UP, true, start));
        assert!(!volume.explains(VOLUME_DOWN, true, start));
        assert!(!volume.explains(VOLUME_UP, false, start));

        volume.report(0, start);
        assert!(volume.explains(VOLUME_UP, false, start));
        assert!(!volume.explains(VOLUME_UP, true, start));
    }

    #[test]
    fn a_later_release_belongs_to_another_keyboard() {
        let start = Instant::now();
        let mut volume = Volume::UNPLUGGED;
        volume.report(VOLUME_DOWN, start);
        volume.report(0, start);
        assert!(!volume.explains(VOLUME_DOWN, false, start + RECENT_RELEASE));
    }
}
