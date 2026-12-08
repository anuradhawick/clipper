use crate::error::{AppError, AppResult};
use tauri::{AppHandle, LogicalPosition, Monitor, Position, WebviewWindow};

pub const MAIN_WINDOW_WIDTH: f64 = 800.0;
pub const MAIN_WINDOW_HEIGHT: f64 = 400.0;

fn get_monitor_for_point(window: &WebviewWindow, x: f64, y: f64, logical: bool) -> Option<Monitor> {
    let Ok(monitors) = window.available_monitors() else {
        return None;
    };

    for monitor in monitors {
        let position = monitor.position(); // Physical position
        let size = monitor.size(); // Physical size
        let scale_factor = monitor.scale_factor(); // Get scale factor

        // Convert physical position to logical position
        let left = position.x as f64 / scale_factor;
        let top = position.y as f64 / scale_factor;
        let right = left + (size.width as f64 / scale_factor);
        let bottom = top + (size.height as f64 / scale_factor);

        // Convert input point to logical coordinates (if they are already not)
        let mut logical_x = x;
        let mut logical_y = y;

        if !logical {
            logical_x /= scale_factor;
            logical_y /= scale_factor;
        }

        // Check if the logical point is within the monitor's logical bounds
        if logical_x >= left && logical_x <= right && logical_y >= top && logical_y <= bottom {
            return Some(monitor);
        }
    }

    None
}

pub fn default_primary_monitor(app: &AppHandle) -> AppResult<Monitor> {
    if let Some(primary_monitor) = app
        .primary_monitor()
        .map_err(|error| AppError::runtime(format!("Unable to query primary monitor: {error}")))?
    {
        return Ok(primary_monitor);
    }

    log::warn!("Could not get the primary monitor");

    // Try to get first available monitor
    app.available_monitors()?
        .into_iter()
        .next()
        .ok_or(AppError::IoError("Could not retrieve any monitor".into()))
}

/// Centers `window` on the primary monitor's work area.
///
/// Uses the window's actual outer size (title bar/borders included) and the
/// primary monitor's work area, converted from physical to logical pixels. This
/// is the same `set_position` mechanism the widget relies on (`move_to_active_monitor`),
/// so it is honored by the X11/XWayland stack the manager window runs on.
pub fn center_window_on_primary_monitor(app: &AppHandle, window: &WebviewWindow) -> AppResult<()> {
    let monitor = default_primary_monitor(app)?;
    let scale = monitor.scale_factor();

    let outer_size = window
        .outer_size()
        .map_err(|error| AppError::runtime(format!("Unable to read outer size: {error}")))?;

    let work_area = monitor.work_area();
    let left = work_area.position.x as f64 / scale;
    let top = work_area.position.y as f64 / scale;
    let area_width = work_area.size.width as f64 / scale;
    let area_height = work_area.size.height as f64 / scale;

    let window_width = outer_size.width as f64 / scale;
    let window_height = outer_size.height as f64 / scale;

    let x = left + (area_width - window_width).max(0.0) / 2.0;
    let y = top + (area_height - window_height).max(0.0) / 2.0;

    window
        .set_position(Position::Logical(LogicalPosition { x, y }))
        .map_err(|error| AppError::runtime(format!("Unable to set position: {error}")))?;
    Ok(())
}

pub fn move_to_active_monitor(
    _app: &AppHandle,
    window: &WebviewWindow,
    x: f64,
    y: f64,
    logical: bool,
) -> AppResult<()> {
    if let Some(monitor) = get_monitor_for_point(window, x, y, logical) {
        let screen_width = monitor.size().width as f64 / monitor.scale_factor();
        let new_x = monitor.position().x as f64 / monitor.scale_factor() + screen_width / 2.0
            - MAIN_WINDOW_WIDTH / 2.0;
        #[cfg(target_os = "macos")]
        let top = monitor.work_area().position.y.max(monitor.position().y);
        #[cfg(not(target_os = "macos"))]
        let top = monitor.position().y;
        let new_y = top as f64 / monitor.scale_factor();

        window
            .set_position(Position::Logical(LogicalPosition { x: new_x, y: new_y }))
            .map_err(|error| AppError::runtime(format!("Unable to set position: {error}")))?;
    }
    Ok(())
}
