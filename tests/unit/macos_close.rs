use super::*;
use crate::ui::native::cocoa::{class, objc_allocateClassPair, objc_registerClassPair};

#[test]
fn close_delegate_registers_a_bool_callback_and_allows_close_without_a_bridge() {
    let name = CString::new("AgentConductorCloseTestDelegate").unwrap();
    // SAFETY: the named class is new in this process and inherits from NSObject.
    let delegate_class = unsafe { objc_allocateClassPair(class("NSObject"), name.as_ptr(), 0) };
    assert!(!delegate_class.is_null());
    register(delegate_class);
    // SAFETY: the class is still unregistered and register installed its method.
    unsafe { objc_registerClassPair(delegate_class) };
    let delegate = send0(delegate_class, "new");
    // SAFETY: windowShouldClose: has the registered Objective-C BOOL signature.
    let answer =
        unsafe {
            transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel, Id) -> bool>(
                objc_msgSend,
            )(delegate, sel("windowShouldClose:"), std::ptr::null_mut())
        };
    assert!(answer);
    send0(delegate, "release");
}
