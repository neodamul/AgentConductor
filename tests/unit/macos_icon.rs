//! Exercise the system icon renderer with an Apple application present on macOS.
use super::*;

#[test]
fn existing_app_yields_a_png_and_an_unknown_bundle_yields_no_icon() {
    // SAFETY: all AppKit objects from the renderer are consumed before this test pops its pool.
    let pool = unsafe { objc_autoreleasePoolPush() };
    let missing = render("org.agentconductor.coverage-fixture.nonexistent");
    let finder = render("com.apple.finder");
    // SAFETY: this thread owns the pool and neither result contains an Objective-C pointer.
    unsafe { objc_autoreleasePoolPop(pool) };
    assert_eq!(missing, None);
    let png = finder.expect("Finder is registered on macOS");
    assert!(png.starts_with("data:image/png;base64,iVBORw0KGgo"));
    assert!(png.len() <= 64 * 1024);
    assert_eq!(icon(Provider::Custom), None);
}
