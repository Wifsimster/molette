//! Lets the shortcut recorder read a chord another program answers to.
//!
//! Such a program swallows the chord in a keyboard hook of its own, before any
//! window sees it. Windows calls the newest hook first, so one installed when
//! recording starts can end the chain there: the key still reaches Molette's
//! window, and the other program never hears of it.

#![expect(unsafe_code, reason = "keyboard hooks are a Win32 call")]

use std::cell::Cell;

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetWindowThreadProcessId, HC_ACTION, HHOOK,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

use crate::error::AppError;

thread_local! {
    /// Only the main thread, whose message loop runs the hook, sets this.
    static HOOK: Cell<Option<HHOOK>> = const { Cell::new(None) };
}

/// Start or stop keeping key presses from other programs. Main thread only.
pub fn claim_keys(claim: bool) -> Result<(), AppError> {
    if let Some(hook) = HOOK.take() {
        // SAFETY: a hook this thread installed and has not removed yet.
        unsafe { UnhookWindowsHookEx(hook) }?;
    }
    if claim {
        // SAFETY: the callback has the required signature and lives as long as
        // the process.
        let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0) }?;
        HOOK.set(Some(hook));
    }
    Ok(())
}

/// Releases always go through, so that no program believes a key held before
/// recording is still down.
unsafe extern "system" fn on_key(code: i32, message: WPARAM, event: LPARAM) -> LRESULT {
    let pressed = u32::try_from(message.0).is_ok_and(|m| m == WM_KEYDOWN || m == WM_SYSKEYDOWN);
    if u32::try_from(code) == Ok(HC_ACTION) && pressed && in_front() {
        return LRESULT(0);
    }
    // SAFETY: passes on the arguments Windows gave.
    unsafe { CallNextHookEx(None, code, message, event) }
}

fn in_front() -> bool {
    let mut process = 0;
    // SAFETY: a null window leaves `process` at 0, which is never ours.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&raw mut process)) };
    process == std::process::id()
}
