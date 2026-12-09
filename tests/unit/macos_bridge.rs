use super::*;

#[test]
fn bridge_accepts_exact_utf8_boundary_and_rejects_invalid_nsstring_input() {
    let pool = send0(class("NSAutoreleasePool"), "new");
    let valid = "한".repeat(21_845) + "x";
    assert_eq!(valid.len(), 65_536);
    assert_eq!(text(string(&valid).unwrap()).unwrap(), valid);
    let oversized = valid + "x";
    assert_eq!(
        text(string(&oversized).unwrap()).unwrap_err(),
        crate::ui::messages::text("native.native_request_exceeds_64_kib")
    );

    let non_string = send0(class("NSObject"), "new");
    assert_eq!(
        text(non_string).unwrap_err(),
        crate::ui::messages::text("native.native_message_must_be_a_utf_8_json")
    );
    send0(non_string, "release");

    let bytes = b"{\"kind\":\"snapshot\"}\0{}";
    type InitString = unsafe extern "C" fn(Id, Sel, *const u8, usize, usize) -> Id;
    // SAFETY: this uses NSString's initWithBytes:length:encoding: ABI.
    // The bounded input remains live for the copying initializer.
    let embedded_nul = unsafe {
        transmute::<unsafe extern "C" fn(), InitString>(objc_msgSend)(
            send0(class("NSString"), "alloc"),
            sel("initWithBytes:length:encoding:"),
            bytes.as_ptr(),
            bytes.len(),
            4,
        )
    };
    assert!(!embedded_nul.is_null());
    assert_eq!(
        text(embedded_nul).unwrap_err(),
        crate::ui::messages::text("native.embedded_nul_in_native_message")
    );
    send0(embedded_nul, "release");
    send0(pool, "drain");
}

#[test]
fn webkit_delegate_registers_the_navigation_and_reply_selectors() {
    let pool = send0(class("NSAutoreleasePool"), "new");
    let delegate = bridge_delegate().unwrap();
    for name in [
        "userContentController:didReceiveScriptMessage:replyHandler:",
        "webView:decidePolicyForNavigationAction:decisionHandler:",
    ] {
        // SAFETY: delegate is the live NSObject returned by bridge_delegate and
        // respondsToSelector: accepts a selector and returns BOOL.
        let implemented = unsafe {
            transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Sel, Sel) -> bool>(
                objc_msgSend,
            )(delegate, sel("respondsToSelector:"), sel(name))
        };
        assert!(implemented, "missing {name}");
    }
    send0(delegate, "release");
    send0(pool, "drain");
}

#[test]
fn navigation_policy_allows_only_the_owned_embedded_document() {
    use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
    static REQUEST: AtomicUsize = AtomicUsize::new(0);
    static POLICY: AtomicIsize = AtomicIsize::new(-1);

    extern "C" fn request(_: Id, _: Sel) -> Id {
        REQUEST.load(Ordering::SeqCst) as Id
    }
    extern "C" fn decide(_: Id, policy: isize) {
        POLICY.store(policy, Ordering::SeqCst);
    }

    let pool = send0(class("NSAutoreleasePool"), "new");
    let name = CString::new("AgentConductorNavigationTestAction").unwrap();
    // SAFETY: the fresh class inherits from NSObject, and the selector uses the
    // same object-returning ABI as request(). No application window is created.
    let action_class = unsafe { objc_allocateClassPair(class("NSObject"), name.as_ptr(), 0) };
    assert!(!action_class.is_null());
    // SAFETY: the class is not yet registered and each method matches its selector's signature.
    unsafe {
        class_addMethod(
            action_class,
            sel("request"),
            transmute::<extern "C" fn(Id, Sel) -> Id, unsafe extern "C" fn()>(request),
            CString::new("@@:").unwrap().as_ptr(),
        );
        objc_registerClassPair(action_class);
    }
    let action = send0(action_class, "new");
    let mut block = Block {
        isa: std::ptr::null_mut(),
        flags: 0,
        reserved: 0,
        invoke: decide as *const () as Id,
        descriptor: std::ptr::null_mut(),
    };
    for (url, expected) in [
        ("about:blank", 1),
        ("https://example.test/", 0),
        ("file:///tmp/outside", 0),
    ] {
        let nsurl = send1(class("NSURL"), "URLWithString:", string(url).unwrap());
        let request = send1(class("NSURLRequest"), "requestWithURL:", nsurl);
        REQUEST.store(request as usize, Ordering::SeqCst);
        POLICY.store(-1, Ordering::SeqCst);
        navigation(
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            action,
            &mut block as *mut Block as Id,
        );
        assert_eq!(POLICY.load(Ordering::SeqCst), expected, "{url}");
    }
    REQUEST.store(0, Ordering::SeqCst);
    POLICY.store(-1, Ordering::SeqCst);
    navigation(
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        action,
        &mut block as *mut Block as Id,
    );
    assert_eq!(POLICY.load(Ordering::SeqCst), 0);
    send0(action, "release");
    send0(pool, "drain");
}

#[test]
fn native_reply_delivers_exact_value_or_error_and_rejects_an_unavailable_bridge() {
    use std::sync::Mutex;
    static OBSERVED: Mutex<Option<(Option<String>, Option<String>)>> = Mutex::new(None);

    extern "C" fn capture(_: Id, value: Id, error: Id) {
        let read = |object: Id| (!object.is_null()).then(|| text(object).unwrap());
        *OBSERVED.lock().unwrap() = Some((read(value), read(error)));
    }

    let pool = send0(class("NSAutoreleasePool"), "new");
    let mut block = Block {
        isa: std::ptr::null_mut(),
        flags: 0,
        reserved: 0,
        invoke: capture as *const () as Id,
        descriptor: std::ptr::null_mut(),
    };
    let block_ptr = &mut block as *mut Block as Id;
    reply(block_ptr, Ok("{\"ok\":true}".into()));
    assert_eq!(
        OBSERVED.lock().unwrap().take(),
        Some((Some("{\"ok\":true}".into()), None))
    );
    reply(block_ptr, Err("rejected".into()));
    assert_eq!(
        OBSERVED.lock().unwrap().take(),
        Some((None, Some("rejected".into())))
    );

    assert!(BRIDGE.get().is_none());
    message(
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        block_ptr,
    );
    assert_eq!(
        OBSERVED.lock().unwrap().take(),
        Some((
            None,
            Some(crate::ui::messages::text("native.native_bridge_unavailable").into())
        ))
    );
    send0(pool, "drain");
}
