//! Puts the computer to sleep through `SetSuspendState`.

use std::io;
use std::ptr;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_SUCCESS, GetLastError, HANDLE, LUID, SetLastError,
};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED,
    SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
};
use windows_sys::Win32::System::Power::SetSuspendState;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Suspend the computer, off the caller's thread: Windows does not document
/// whether the call returns before the computer resumes.
pub(super) fn sleep() {
    std::thread::spawn(|| {
        if let Err(error) = suspend() {
            tracing::warn!(%error, "could not put the computer to sleep");
        }
    });
}

fn suspend() -> io::Result<()> {
    enable_shutdown_privilege()?;
    // The first argument asks for sleep, not hibernation. The known
    // `rundll32 powrprof.dll,SetSuspendState 0,1,0` hibernates only because
    // rundll32 does not pass its arguments on. The last one keeps the events
    // that wake the computer.
    //
    // SAFETY: SetSuspendState takes three flags and no pointer.
    if unsafe { SetSuspendState(false, false, false) } {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Enable the privilege `SetSuspendState` requires. Every user's processes hold
/// it, disabled until they ask.
fn enable_shutdown_privilege() -> io::Result<()> {
    let mut token: HANDLE = ptr::null_mut();
    // SAFETY: the pseudo-handle of the current process is always valid, and
    // `token` is a valid place for the handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &raw mut token) }
        == 0
    {
        return Err(io::Error::last_os_error());
    }
    let result = enable_shutdown_privilege_in(token);
    // SAFETY: `token` was opened above and is closed only here.
    unsafe { CloseHandle(token) };
    result
}

fn enable_shutdown_privilege_in(token: HANDLE) -> io::Result<()> {
    let mut luid = LUID::default();
    // SAFETY: a null system name means this computer, the privilege name is a
    // NUL-terminated constant, and `luid` is a valid place for the result.
    if unsafe { LookupPrivilegeValueW(ptr::null(), SE_SHUTDOWN_NAME, &raw mut luid) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let privileges = TOKEN_PRIVILEGES {
        PrivilegeCount: 1,
        Privileges: [LUID_AND_ATTRIBUTES {
            Luid: luid,
            Attributes: SE_PRIVILEGE_ENABLED,
        }],
    };
    // The call succeeds even when the token lacks the privilege: only the last
    // error tells.
    //
    // SAFETY: `token` is open for adjusting, `privileges` holds the one entry
    // it counts, and the previous state is not asked for.
    let error = unsafe {
        SetLastError(ERROR_SUCCESS);
        AdjustTokenPrivileges(
            token,
            0,
            &raw const privileges,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
        );
        GetLastError()
    };
    if error == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(error.cast_signed()))
    }
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LUID};
    use windows_sys::Win32::Security::{
        LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, PRIVILEGE_SET, PrivilegeCheck,
        SE_SHUTDOWN_NAME, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    use super::enable_shutdown_privilege;

    fn shutdown_privilege_is_enabled() -> bool {
        let mut token: HANDLE = ptr::null_mut();
        let mut luid = LUID::default();
        let mut enabled = 0;
        // SAFETY: every pointer is to a live local of the type the call wants,
        // and the token is closed once.
        unsafe {
            assert_ne!(
                OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token),
                0
            );
            assert_ne!(
                LookupPrivilegeValueW(ptr::null(), SE_SHUTDOWN_NAME, &raw mut luid),
                0
            );
            let mut required = PRIVILEGE_SET {
                PrivilegeCount: 1,
                Control: 0,
                Privilege: [LUID_AND_ATTRIBUTES {
                    Luid: luid,
                    Attributes: 0,
                }],
            };
            assert_ne!(
                PrivilegeCheck(token, &raw mut required, &raw mut enabled),
                0
            );
            CloseHandle(token);
        }
        enabled != 0
    }

    /// Stops short of the suspend itself, which would put the machine running
    /// the tests to sleep.
    #[test]
    fn the_privilege_to_suspend_gets_enabled() {
        enable_shutdown_privilege().expect("a user's process holds the privilege");
        assert!(shutdown_privilege_is_enabled());
    }
}
