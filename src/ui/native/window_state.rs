//! GitHub #1213: the Windows window reopens where it was left. macOS keeps its frame through
//! AppKit's autosave; this file plays that part for tao. Position is in physical pixels like the
//! monitors it is checked against; size is logical so the minimum holds at every scale.
#![cfg_attr(not(windows), allow(dead_code))]
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const MIN_WIDTH: f64 = 960.;
pub const MIN_HEIGHT: f64 = 640.;
/// How much of the title bar must lie on a monitor for the operator to grab it.
const GRIP_WIDTH: i32 = 120;
const GRIP_HEIGHT: i32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub maximized: bool,
    #[serde(default)]
    pub fullscreen: bool,
}

/// A monitor in physical pixels with its scale factor.
#[derive(Clone, Copy, Debug)]
pub struct Monitor {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

pub fn path() -> Option<PathBuf> {
    crate::desktop::workspace()
        .ok()
        .and_then(|dir| dir.parent().map(|parent| parent.join("window.json")))
}

pub fn load(path: &Path) -> Option<WindowState> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

pub fn save(path: &Path, state: &WindowState) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec(state)?)?;
    std::fs::rename(temporary, path)
}

/// Returns the state to restore, or `None` for the default centred window: when no monitor
/// shows the title bar (a display was unplugged or the file is foreign). Sizes never go below
/// the minimum, nor beyond the monitor that shows the window.
pub fn clamp(state: WindowState, monitors: &[Monitor]) -> Option<WindowState> {
    if !(state.width.is_finite() && state.height.is_finite()) {
        return None;
    }
    let monitor = monitors.iter().find(|m| {
        let left = i64::from(state.x).max(i64::from(m.x));
        let right =
            (i64::from(state.x) + i64::from(GRIP_WIDTH)).min(i64::from(m.x) + i64::from(m.width));
        let top = i64::from(state.y).max(i64::from(m.y));
        let bottom =
            (i64::from(state.y) + i64::from(GRIP_HEIGHT)).min(i64::from(m.y) + i64::from(m.height));
        right - left >= i64::from(GRIP_WIDTH).min(i64::from(m.width))
            && bottom - top >= i64::from(GRIP_HEIGHT)
    })?;
    let fit_width = f64::from(monitor.width) / monitor.scale;
    let fit_height = f64::from(monitor.height) / monitor.scale;
    Some(WindowState {
        width: state.width.min(fit_width).max(MIN_WIDTH),
        height: state.height.min(fit_height).max(MIN_HEIGHT),
        ..state
    })
}

#[cfg(test)]
#[path = "../../../tests/unit/window_state.rs"]
mod tests;
