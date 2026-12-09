use super::*;
use crate::ui::messages::text;
use std::ffi::CStr;

#[test]
fn the_appkit_menu_binds_window_actions_and_edit_shortcuts() {
    let pool = send0(class("NSAutoreleasePool"), "new");
    let window_target = send0(class("NSObject"), "new");
    let menu = build(window_target).unwrap();
    for (group, title, key, action, target) in [
        (
            "AgentConductor",
            text("native.quit_agentconductor"),
            "q",
            "performClose:",
            window_target,
        ),
        (
            text("native.window"),
            text("native.close_window"),
            "w",
            "performClose:",
            window_target,
        ),
        (
            text("native.edit"),
            text("native.undo"),
            "z",
            "undo:",
            std::ptr::null_mut(),
        ),
        (
            text("native.edit"),
            text("native.cut"),
            "x",
            "cut:",
            std::ptr::null_mut(),
        ),
        (
            text("native.edit"),
            text("native.copy"),
            "c",
            "copy:",
            std::ptr::null_mut(),
        ),
        (
            text("native.edit"),
            text("native.paste"),
            "v",
            "paste:",
            std::ptr::null_mut(),
        ),
        (
            text("native.edit"),
            text("native.select_all"),
            "a",
            "selectAll:",
            std::ptr::null_mut(),
        ),
    ] {
        let group_item = send1(menu, "itemWithTitle:", string(group).unwrap());
        assert!(!group_item.is_null(), "{group}");
        let submenu = send0(group_item, "submenu");
        assert!(!submenu.is_null(), "{group}");
        let item = send1(submenu, "itemWithTitle:", string(title).unwrap());
        assert!(!item.is_null(), "{title}");
        let key_equivalent =
            send0(send0(item, "keyEquivalent"), "UTF8String").cast::<std::ffi::c_char>();
        assert!(!key_equivalent.is_null());
        // SAFETY: NSString's UTF8String is NUL terminated and the menu owns this item.
        let key_equivalent = unsafe { CStr::from_ptr(key_equivalent) };
        assert_eq!(key_equivalent.to_bytes(), key.as_bytes());
        assert_eq!(send0(item, "action"), sel(action));
        assert_eq!(send0(item, "target"), target);
    }
    send0(menu, "release");
    send0(window_target, "release");
    send0(pool, "drain");
}
