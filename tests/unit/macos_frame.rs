use super::super::{objc_allocateClassPair, objc_registerClassPair};
use super::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static HAS_FRAME: AtomicBool = AtomicBool::new(false);
static CENTERED: AtomicUsize = AtomicUsize::new(0);
static AUTOSAVED: AtomicUsize = AtomicUsize::new(0);

extern "C" fn frame_exists(_: Id, _: Sel, _: Id) -> bool {
    HAS_FRAME.load(Ordering::SeqCst)
}
extern "C" fn set_autosave(_: Id, _: Sel, _: Id) -> bool {
    AUTOSAVED.fetch_add(1, Ordering::SeqCst);
    true
}
extern "C" fn center(_: Id, _: Sel) {
    CENTERED.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn frame_restore_centers_only_a_window_without_a_saved_frame() {
    let pool = send0(class("NSAutoreleasePool"), "new");
    let name = CString::new("AgentConductorFrameTestWindow").unwrap();
    // SAFETY: the new test class derives from NSObject, and each selector is
    // paired with the Objective-C method signature used by restore.
    let window_class = unsafe { objc_allocateClassPair(class("NSObject"), name.as_ptr(), 0) };
    assert!(!window_class.is_null());
    // SAFETY: the class is not yet registered and each method matches its selector's signature.
    unsafe {
        class_addMethod(
            window_class,
            sel("setFrameUsingName:"),
            transmute::<extern "C" fn(Id, Sel, Id) -> bool, unsafe extern "C" fn()>(frame_exists),
            CString::new("B@:@").unwrap().as_ptr(),
        );
        class_addMethod(
            window_class,
            sel("setFrameAutosaveName:"),
            transmute::<extern "C" fn(Id, Sel, Id) -> bool, unsafe extern "C" fn()>(set_autosave),
            CString::new("B@:@").unwrap().as_ptr(),
        );
        class_addMethod(
            window_class,
            sel("center"),
            transmute::<extern "C" fn(Id, Sel), unsafe extern "C" fn()>(center),
            CString::new("v@:").unwrap().as_ptr(),
        );
        objc_registerClassPair(window_class);
    }
    let window = send0(window_class, "new");
    HAS_FRAME.store(false, Ordering::SeqCst);
    CENTERED.store(0, Ordering::SeqCst);
    AUTOSAVED.store(0, Ordering::SeqCst);
    restore(window).unwrap();
    assert_eq!(CENTERED.load(Ordering::SeqCst), 1);
    assert_eq!(AUTOSAVED.load(Ordering::SeqCst), 1);
    HAS_FRAME.store(true, Ordering::SeqCst);
    restore(window).unwrap();
    assert_eq!(CENTERED.load(Ordering::SeqCst), 1);
    assert_eq!(AUTOSAVED.load(Ordering::SeqCst), 2);
    send0(window, "release");
    send0(pool, "drain");
}

#[test]
fn fullscreen_delegate_registers_the_expected_callbacks() {
    let pool = send0(class("NSAutoreleasePool"), "new");
    let name = CString::new("AgentConductorFrameTestDelegate").unwrap();
    // SAFETY: a fresh class is registered only after its callback methods are installed.
    let delegate_class = unsafe { objc_allocateClassPair(class("NSObject"), name.as_ptr(), 0) };
    assert!(!delegate_class.is_null());
    register(delegate_class);
    // SAFETY: every method of the delegate class was added above.
    unsafe { objc_registerClassPair(delegate_class) };
    let delegate = send0(delegate_class, "new");
    for selector in ["windowDidEnterFullScreen:", "windowDidExitFullScreen:"] {
        // SAFETY: respondsToSelector: is invoked with its BOOL-returning signature.
        let responds = unsafe {
            transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel, Sel) -> bool>(
                objc_msgSend,
            )(delegate, sel("respondsToSelector:"), sel(selector))
        };
        assert!(responds, "missing {selector}");
    }
    send0(delegate, "release");
    send0(pool, "drain");
}
