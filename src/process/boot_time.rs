//! Boot boundary for retained startup process records.
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use std::time::Duration;
use std::time::SystemTime;

#[cfg(windows)]
pub(super) fn boot_time() -> Option<SystemTime> {
    use windows_sys::Win32::System::SystemInformation::GetTickCount64;
    // SAFETY: the uptime API has no inputs or output pointers.
    let uptime = unsafe { GetTickCount64() };
    SystemTime::now().checked_sub(Duration::from_millis(uptime))
}

#[cfg(target_os = "macos")]
pub(super) fn boot_time() -> Option<SystemTime> {
    let mut boot = libc::timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut len = std::mem::size_of_val(&boot);
    // SAFETY: the C string is terminated, and boot and len are valid output buffers.
    let read = unsafe {
        libc::sysctlbyname(
            c"kern.boottime".as_ptr(),
            (&raw mut boot).cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if read != 0 || len != std::mem::size_of_val(&boot) {
        return None;
    }
    std::time::UNIX_EPOCH.checked_add(Duration::new(
        boot.tv_sec.try_into().ok()?,
        u32::try_from(boot.tv_usec).ok()?.checked_mul(1000)?,
    ))
}

#[cfg(target_os = "linux")]
pub(super) fn boot_time() -> Option<SystemTime> {
    let mut uptime = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: uptime is a valid output pointer and CLOCK_BOOTTIME includes suspended time.
    if unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut uptime) } != 0 {
        return None;
    }
    SystemTime::now().checked_sub(Duration::new(
        uptime.tv_sec.try_into().ok()?,
        uptime.tv_nsec.try_into().ok()?,
    ))
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub(super) fn boot_time() -> Option<SystemTime> {
    None
}
