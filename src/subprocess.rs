//! Background process I/O without allocating a Windows console window.
use std::{ffi::OsStr, process::Command};
pub fn command(program: impl AsRef<OsStr>) -> Command {
    #[cfg(feature = "e2e")]
    let program = e2e_opener(program.as_ref());
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = &mut command;
    command
}
/// Reuse a calling terminal for CLI commands; never allocate a new console.
pub fn attach_parent_console() {
    #[cfg(windows)]
    // SAFETY: AttachConsole takes a constant process id and no pointers; failure is harmless and the result is ignored.
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(
            windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS,
        );
    }
}

/// GitHub #1317: in the e2e harness build, Finder/Explorer/browser launches go to the program in
/// `AC_E2E_OPEN`, which records them, so a walkthrough opens no window on the machine running it.
#[cfg(feature = "e2e")]
fn e2e_opener(program: &OsStr) -> std::ffi::OsString {
    match std::env::var_os("AC_E2E_OPEN") {
        Some(fake)
            if ["/usr/bin/open", "explorer.exe", "xdg-open"]
                .map(OsStr::new)
                .contains(&program) =>
        {
            fake
        }
        _ => program.to_owned(),
    }
}
