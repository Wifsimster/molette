//! Bluetooth headsets and microphones, as Windows sees them.
//!
//! Windows pairs them, carries their sound and reads their battery through the
//! hands-free profile. Molette only asks it: nothing is sent to the device, so
//! what its maker's phone app sets stays out of reach.
//!
//! A paired device has one node of its own, and one per service it offers. Its
//! own node knows whether it is connected, the hands-free one its battery.

#![expect(unsafe_code, reason = "the device tree is only reachable through FFI")]

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT, CM_Get_DevNode_PropertyW,
    CM_Get_Device_ID_List_SizeW, CM_Get_Device_ID_ListW, CM_LOCATE_DEVNODE_NORMAL,
    CM_Locate_DevNodeW, CR_SUCCESS,
};
use windows::Win32::Devices::Properties::{
    DEVPKEY_Device_FriendlyName, DEVPROP_TYPE_BOOLEAN, DEVPROP_TYPE_BYTE, DEVPROP_TYPE_STRING,
    DEVPROPTYPE,
};
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::{GUID, HSTRING, w};

use crate::headset::HeadsetBattery;

const DEVICE: &str = r"BTHENUM\DEV_";
const HANDS_FREE: &str = r"BTHENUM\{0000111E-0000-1000-8000-00805F9B34FB}";
/// What Windows adds to the name of the hands-free side of a device.
const HANDS_FREE_NAME: &str = " Hands-Free";
/// Tells the ids Molette gives these devices from the others.
const ID: &str = "bluetooth-";

/// `System.Devices.Connected`.
const CONNECTED: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x83da6326_97a6_4088_9453_a1923f573b29),
    pid: 15,
};
/// What the Windows settings show as the battery, in percent. Microsoft does
/// not document it.
const BATTERY: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
    pid: 2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Headset,
    Microphone,
}

#[derive(Debug)]
pub struct Bluetooth {
    pub id: String,
    pub name: String,
    pub online: bool,
    /// Never said to be charging: the hands-free profile does not tell.
    pub battery: Option<HeadsetBattery>,
}

/// The paired devices Molette knows, connected or not.
pub fn list(kind: Kind) -> Vec<Bluetooth> {
    let nodes = nodes();
    nodes
        .iter()
        .filter_map(|node| {
            let (address, _) = node.strip_prefix(DEVICE)?.split_once('\\')?;
            let device = locate(node)?;
            let name = text(device, &DEVPKEY_Device_FriendlyName)?;
            if kind_of(&name)? != kind {
                return None;
            }
            let online = byte(device, &CONNECTED, DEVPROP_TYPE_BOOLEAN).is_some_and(|on| on != 0);
            let battery = || {
                let hands_free = nodes.iter().find(|node| {
                    node.starts_with(HANDS_FREE) && address_of(node) == Some(address)
                })?;
                byte(locate(hands_free)?, &BATTERY, DEVPROP_TYPE_BYTE)
            };
            Some(Bluetooth {
                id: format!("{ID}{}", address.to_ascii_lowercase()),
                name: plain_name(&name).to_owned(),
                online,
                // Windows remembers the last level of a device that left.
                battery: online
                    .then(battery)
                    .flatten()
                    .filter(|percentage| *percentage <= 100)
                    .map(|percentage| HeadsetBattery {
                        percentage,
                        charging: false,
                        full: false,
                    }),
            })
        })
        .collect()
}

/// Whether [`list`] gave this id.
pub fn owns(id: &str) -> bool {
    id.starts_with(ID)
}

/// Whether this is the hands-free side of a device, in telephone quality.
pub fn is_hands_free(name: &str) -> bool {
    name.ends_with(HANDS_FREE_NAME)
}

/// The name both sides of a device share, without the serial number that ends
/// those of DJI: "DJI Mic Mini 2-F94C32 Hands-Free" is a "DJI Mic Mini 2".
pub fn plain_name(name: &str) -> &str {
    let name = name.strip_suffix(HANDS_FREE_NAME).unwrap_or(name);
    match name.rsplit_once('-') {
        Some((model, serial))
            if kind_of(name) == Some(Kind::Microphone)
                && serial.len() == 6
                && serial.bytes().all(|byte| byte.is_ascii_hexdigit()) =>
        {
            model
        }
        _ => name,
    }
}

fn kind_of(name: &str) -> Option<Kind> {
    if name.contains("Shokz") {
        Some(Kind::Headset)
    } else if name.starts_with("DJI Mic") {
        Some(Kind::Microphone)
    } else {
        None
    }
}

/// The address in a service's node: `BTHENUM\{service}_…\…&A00CE2D512CB_C00000000`.
fn address_of(node: &str) -> Option<&str> {
    let (_, end) = node.rsplit_once('&')?;
    end.split_once('_').map(|(address, _)| address)
}

// ── Device tree ──────────────────────────────────────────────────────────

/// The nodes of the paired devices and of their services.
fn nodes() -> Vec<String> {
    let filter = w!("BTHENUM");
    let flags = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
    let mut length = 0;
    // SAFETY: a static string, and a length that outlives the call.
    if unsafe { CM_Get_Device_ID_List_SizeW(&raw mut length, filter, flags) } != CR_SUCCESS {
        return Vec::new();
    }
    let mut buffer = vec![0; length as usize];
    // SAFETY: a static string; the call gets the length of the buffer.
    if unsafe { CM_Get_Device_ID_ListW(filter, &mut buffer, flags) } != CR_SUCCESS {
        return Vec::new();
    }
    buffer
        .split(|unit| *unit == 0)
        .filter(|id| !id.is_empty())
        .map(|id| String::from_utf16_lossy(id).to_ascii_uppercase())
        .collect()
}

fn locate(node: &str) -> Option<u32> {
    let mut found = 0;
    // SAFETY: the string and the result outlive the call.
    let status = unsafe {
        CM_Locate_DevNodeW(
            &raw mut found,
            &HSTRING::from(node),
            CM_LOCATE_DEVNODE_NORMAL,
        )
    };
    (status == CR_SUCCESS).then_some(found)
}

fn byte(node: u32, key: &DEVPROPKEY, kind: DEVPROPTYPE) -> Option<u8> {
    property(node, key, kind)?.first().copied()
}

fn text(node: u32, key: &DEVPROPKEY) -> Option<String> {
    let bytes = property(node, key, DEVPROP_TYPE_STRING)?;
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .take_while(|unit| *unit != 0)
        .collect();
    String::from_utf16(&units).ok()
}

fn property(node: u32, key: &DEVPROPKEY, wanted: DEVPROPTYPE) -> Option<Vec<u8>> {
    // A Bluetooth name takes 248 bytes at most.
    let mut buffer = vec![0; 1024];
    let mut length = 1024;
    let mut kind = DEVPROPTYPE::default();
    // SAFETY: every pointer outlives the call, which gets the buffer's length.
    let status = unsafe {
        CM_Get_DevNode_PropertyW(
            node,
            key,
            &raw mut kind,
            Some(buffer.as_mut_ptr()),
            &raw mut length,
            0,
        )
    };
    buffer.truncate(length as usize);
    (status == CR_SUCCESS && kind == wanted).then_some(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_of_a_device_share_a_name() {
        assert_eq!(
            plain_name("OpenRun Pro 2 by Shokz Hands-Free"),
            "OpenRun Pro 2 by Shokz"
        );
        assert_eq!(
            plain_name("DJI Mic Mini 2-F94C32 Hands-Free"),
            "DJI Mic Mini 2"
        );
        assert_eq!(plain_name("DJI Mic Mini 2"), "DJI Mic Mini 2");
        // Not a device whose name ends with a serial number.
        assert_eq!(plain_name("Speaker-ABCDEF"), "Speaker-ABCDEF");
    }

    #[test]
    fn only_known_devices_are_listed() {
        assert_eq!(kind_of("OpenRun Pro 2 by Shokz"), Some(Kind::Headset));
        assert_eq!(kind_of("DJI Mic Mini 2-F94C32"), Some(Kind::Microphone));
        // Molette already drives this one through its receiver.
        assert_eq!(kind_of("PRO X 2"), None);
    }

    #[test]
    fn a_service_belongs_to_the_device_with_its_address() {
        let node = r"BTHENUM\{0000111E-0000-1000-8000-00805F9B34FB}_VID&000102B0_PID&0000\7&2775CE92&0&A00CE2D512CB_C00000000";
        assert_eq!(address_of(node), Some("A00CE2D512CB"));
    }

    /// Reads the paired devices: `cargo test bluetooth -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a Bluetooth headset or microphone"]
    #[expect(clippy::print_stdout, reason = "a diagnostic")]
    fn probe() {
        for kind in [Kind::Headset, Kind::Microphone] {
            println!("{:?}", list(kind));
        }
    }
}
