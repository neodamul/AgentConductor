//! GitHub #1213: the window reopens where it was left, at the same size and in full screen if
//! it was, on every launch including update restarts. AppKit keeps the frame on a visible
//! screen; the full-screen flag lives beside it in the user defaults.
use super::{Id, Sel, class, class_addMethod, objc_msgSend, sel, send0, send1, string};
use std::{ffi::CString, mem::transmute};

const AUTOSAVE: &str = "AgentConductorMain";
const FULL_SCREEN: &str = "AgentConductorFullScreen";

fn remember_full_screen(on: bool) {
    let Ok(key) = string(FULL_SCREEN) else {
        return;
    };
    let defaults = send0(class("NSUserDefaults"), "standardUserDefaults");
    // SAFETY: objc_msgSend is cast to `setBool:forKey:`'s signature; `defaults` and `key` are live.
    unsafe {
        transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel, bool, Id)>(objc_msgSend)(
            defaults,
            sel("setBool:forKey:"),
            on,
            key,
        );
    }
}

extern "C" fn entered_full_screen(_: Id, _: Sel, _: Id) {
    remember_full_screen(true);
}

extern "C" fn exited_full_screen(_: Id, _: Sel, _: Id) {
    remember_full_screen(false);
}

/// Adds the full-screen notifications to the window delegate class before it is registered.
pub(super) fn register(delegate_class: Id) {
    let encoding = CString::new("v@:@").unwrap();
    for (name, method) in [
        (
            "windowDidEnterFullScreen:",
            entered_full_screen as extern "C" fn(Id, Sel, Id),
        ),
        ("windowDidExitFullScreen:", exited_full_screen),
    ] {
        // SAFETY: the class is not yet registered; the selector, `v@:@` encoding and method signature agree.
        unsafe {
            class_addMethod(
                delegate_class,
                sel(name),
                transmute::<extern "C" fn(Id, Sel, Id), unsafe extern "C" fn()>(method),
                encoding.as_ptr(),
            );
        }
    }
}

/// Before the window shows: restores the saved frame, or centres a first window.
pub(super) fn restore(window: Id) -> Result<(), String> {
    let name = string(AUTOSAVE)?;
    // SAFETY: objc_msgSend is cast to `setFrameUsingName:`'s `fn(Id, Sel, Id) -> BOOL`; both are live.
    let restored =
        unsafe {
            transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel, Id) -> bool>(
                objc_msgSend,
            )(window, sel("setFrameUsingName:"), name)
        };
    send1(window, "setFrameAutosaveName:", name);
    if !restored {
        send0(window, "center");
    }
    Ok(())
}

/// After the window shows: returns it to full screen when it was closed that way.
pub(super) fn restore_full_screen(window: Id) -> Result<(), String> {
    let defaults = send0(class("NSUserDefaults"), "standardUserDefaults");
    // SAFETY: objc_msgSend is cast to `boolForKey:`'s `fn(Id, Sel, Id) -> BOOL`; both are live.
    let full =
        unsafe {
            transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel, Id) -> bool>(
                objc_msgSend,
            )(defaults, sel("boolForKey:"), string(FULL_SCREEN)?)
        };
    if full {
        send1(window, "toggleFullScreen:", std::ptr::null_mut());
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../tests/unit/macos_frame.rs"]
mod tests;
