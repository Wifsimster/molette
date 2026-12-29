//! Blends the Windows title bar into the app.
//!
//! The bar stays Windows' own, so that dragging, snap layouts and the window
//! buttons behave as everywhere else. Only its look changes: the colour of the
//! page, and no title, which the taskbar still shows.

#![expect(unsafe_code, reason = "the look of a title bar is a Win32 call")]

use std::ffi::c_void;

use tauri::WebviewWindow;
use tracing::warn;
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWINDOWATTRIBUTE, DwmSetWindowAttribute,
};
use windows::Win32::UI::Controls::{
    SetWindowThemeAttribute, WTA_NONCLIENT, WTA_OPTIONS, WTNCA_NODRAWCAPTION,
};

/// `--background` in `index.css`.
const PAGE: COLORREF = COLORREF(0x000a_0a0a);
const EDGE: COLORREF = COLORREF(0x0026_2626);

/// Windows 10 knows no title bar colour: its dark bar stays, without the text.
pub fn blend(window: &WebviewWindow) {
    let result = window.hwnd().map(|hwnd| {
        // Tauri's handle comes from another version of the same crate.
        let hwnd = HWND(hwnd.0);
        hide_title(hwnd)
            .and_then(|()| colour(hwnd, DWMWA_CAPTION_COLOR, PAGE))
            .and_then(|()| colour(hwnd, DWMWA_BORDER_COLOR, EDGE))
    });
    match result {
        Ok(Ok(())) => {}
        Ok(Err(error)) => warn!(%error, "kept the title bar of Windows"),
        Err(error) => warn!(%error, "the window has no title bar"),
    }
}

fn hide_title(hwnd: HWND) -> windows::core::Result<()> {
    let options = WTA_OPTIONS {
        dwFlags: WTNCA_NODRAWCAPTION,
        dwMask: WTNCA_NODRAWCAPTION,
    };
    // SAFETY: a live window, and options of the size given.
    unsafe {
        SetWindowThemeAttribute(
            hwnd,
            WTA_NONCLIENT,
            (&raw const options).cast::<c_void>(),
            size::<WTA_OPTIONS>(),
        )
    }
}

fn colour(hwnd: HWND, attribute: DWMWINDOWATTRIBUTE, value: COLORREF) -> windows::core::Result<()> {
    // SAFETY: a live window, and a colour of the size given.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            attribute,
            (&raw const value).cast::<c_void>(),
            size::<COLORREF>(),
        )
    }
}

/// Win32 counts in `u32`; these structures hold a few bytes.
fn size<T>() -> u32 {
    u32::try_from(size_of::<T>()).unwrap_or_default()
}
