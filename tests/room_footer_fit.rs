//! GitHub #1185: the Room workbench leaves exactly the title bar and the footer, so the footer never sits below the window.
const ROOM_CSS: &str = include_str!("../src/ui/room.css");
const START_CSS: &str = include_str!("../src/ui/startup.css");

fn px(css: &str, rule: &str, prop: &str) -> u32 {
    let body = &css[css.find(rule).unwrap_or_else(|| panic!("{rule} missing"))..];
    let body = &body[..body.find('}').unwrap()];
    let value = &body[body
        .find(prop)
        .unwrap_or_else(|| panic!("{rule} has no {prop}"))
        + prop.len()..];
    value[..value.find("px").unwrap()].parse().unwrap()
}

#[test]
fn the_room_workbench_height_subtracts_the_title_bar_and_the_footer() {
    let title = px(ROOM_CSS, ".titlebar{", "height:");
    let footer = px(
        START_CSS,
        "footer.statusbar{box-sizing:border-box;",
        "height:",
    );
    let offset = px(ROOM_CSS, ".workbench{display:grid;", "height:calc(100vh - ");
    assert_eq!(offset, title + footer);
}
