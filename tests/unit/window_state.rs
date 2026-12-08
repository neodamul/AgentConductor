use super::*;

const SCREEN: Monitor = Monitor {
    x: 0,
    y: 0,
    width: 1920,
    height: 1080,
    scale: 1.,
};

fn state(x: i32, y: i32, width: f64, height: f64) -> WindowState {
    WindowState {
        x,
        y,
        width,
        height,
        maximized: false,
        fullscreen: false,
    }
}

#[test]
fn a_visible_window_comes_back_unchanged() {
    let saved = WindowState {
        maximized: true,
        ..state(200, 100, 1300., 900.)
    };
    assert_eq!(clamp(saved, &[SCREEN]), Some(saved));
}

#[test]
fn a_window_on_an_unplugged_display_opens_at_the_default() {
    assert_eq!(clamp(state(2400, 100, 1300., 900.), &[SCREEN]), None);
    assert_eq!(clamp(state(200, 100, 1300., 900.), &[]), None);
}

#[test]
fn a_title_bar_above_the_screen_opens_at_the_default() {
    assert_eq!(clamp(state(200, -200, 1300., 900.), &[SCREEN]), None);
}

#[test]
fn a_window_on_a_second_display_stays_there() {
    let right = Monitor {
        x: 1920,
        y: 0,
        width: 2560,
        height: 1440,
        scale: 2.,
    };
    let saved = state(2400, 200, 1100., 700.);
    assert_eq!(clamp(saved, &[SCREEN, right]), Some(saved));
}

#[test]
fn sizes_stay_between_the_minimum_and_the_monitor() {
    let small = clamp(state(10, 10, 400., 300.), &[SCREEN]).unwrap();
    assert_eq!((small.width, small.height), (MIN_WIDTH, MIN_HEIGHT));
    let large = clamp(state(10, 10, 5000., 4000.), &[SCREEN]).unwrap();
    assert_eq!((large.width, large.height), (1920., 1080.));
    assert_eq!(clamp(state(10, 10, f64::NAN, 700.), &[SCREEN]), None);
}

#[test]
fn the_state_file_round_trips_and_ignores_garbage() {
    let dir = std::env::temp_dir().join(format!("ac-window-state-{}", std::process::id()));
    let path = dir.join("window.json");
    let saved = WindowState {
        fullscreen: true,
        ..state(-50, 40, 1280., 860.)
    };
    save(&path, &saved).unwrap();
    assert_eq!(load(&path), Some(saved));
    std::fs::write(&path, b"not json").unwrap();
    assert_eq!(load(&path), None);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn malformed_window_positions_and_monitor_dimensions_do_not_panic() {
    for saved in [
        state(i32::MAX, 0, 1000., 700.),
        state(i32::MIN, 0, 1000., 700.),
        state(0, i32::MAX, 1000., 700.),
        state(0, i32::MIN, 1000., 700.),
    ] {
        assert_eq!(clamp(saved, &[SCREEN]), None);
    }
    let oversized = Monitor {
        x: 0,
        y: 0,
        width: u32::MAX,
        ..SCREEN
    };
    assert!(clamp(state(0, 0, 1000., 700.), &[oversized]).is_some());
}
