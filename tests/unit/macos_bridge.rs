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
