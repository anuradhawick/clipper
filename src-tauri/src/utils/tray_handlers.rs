use crate::{
    error::{AppError, emit_backend_error},
    utils::{
        monitor_utils::{default_primary_monitor, move_to_active_monitor},
        window_commands::window_show_manager,
    },
};
use mouse_position::mouse_position::Mouse;
use tauri::{AppHandle, Manager, PhysicalPosition};
use tauri::{
    DynRuntime, Result,
    menu::{MenuEvent, MenuItem},
    tray::TrayIconEvent,
};
use tauri::{
    menu::{MenuId, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIcon},
};
use tauri_plugin_opener::OpenerExt;

pub enum TrayMenuItem {
    ShowHide,
    Manager,
    About,
    Quit,
}

impl TrayMenuItem {
    pub fn create_menu_item(self, app: &AppHandle) -> Result<MenuItem<DynRuntime>> {
        match self {
            Self::ShowHide => MenuItemBuilder::with_id("toggle", "Show/Hide").build(app),
            Self::Manager => MenuItemBuilder::with_id("manager", "Manager").build(app),
            Self::About => MenuItemBuilder::with_id("about", "About").build(app),
            Self::Quit => MenuItemBuilder::with_id("quit", "Quit").build(app),
        }
    }
}

impl TryFrom<MenuId> for TrayMenuItem {
    type Error = ();

    fn try_from(value: MenuId) -> std::result::Result<Self, Self::Error> {
        Ok(match value.as_ref() {
            "toggle" => Self::ShowHide,
            "manager" => Self::Manager,
            "about" => Self::About,
            "quit" => Self::Quit,
            _ => return Err(()),
        })
    }
}

pub fn handle_system_tray_menu_event(app: &AppHandle, event: MenuEvent) {
    let Ok(menu_item) = TrayMenuItem::try_from(event.id) else {
        return;
    };
    match menu_item {
        TrayMenuItem::ShowHide => {
            if let Some(window) = app.get_webview_window("main") {
                let is_visible = match window.is_visible() {
                    Ok(value) => value,
                    Err(error) => {
                        let app_error =
                            AppError::runtime(format!("Window visibility check failed: {error}"));
                        emit_backend_error(app, &app_error);
                        log::error!("{}", app_error);
                        return;
                    }
                };

                if is_visible {
                    if let Err(error) = window.hide() {
                        let app_error =
                            AppError::runtime(format!("Window cannot be hidden: {error}"));
                        emit_backend_error(app, &app_error);
                        log::error!("{}", app_error);
                    }
                } else {
                    let position = Mouse::get_mouse_position();
                    match position {
                        Mouse::Position { x, y } => {
                            if let Err(error) =
                                move_to_active_monitor(app, &window, x.into(), y.into(), true)
                            {
                                emit_backend_error(app, &error);
                                log::error!("{}", error);
                            }
                        }
                        Mouse::Error => {
                            log::error!("Error getting mouse position. Moving to primary monitor");
                            let primary_monitor = match default_primary_monitor(app) {
                                Ok(monitor) => monitor,
                                Err(error) => {
                                    emit_backend_error(app, &error);
                                    log::error!("{}", error);
                                    return;
                                }
                            };
                            if let Err(error) = move_to_active_monitor(
                                app,
                                &window,
                                primary_monitor.position().x.into(),
                                primary_monitor.position().y.into(),
                                false,
                            ) {
                                emit_backend_error(app, &error);
                                log::error!("{}", error);
                            }
                        }
                    }
                    if let Err(error) = window.show() {
                        let app_error =
                            AppError::runtime(format!("Window cannot be displayed: {error}"));
                        emit_backend_error(app, &app_error);
                        log::error!("{}", app_error);
                    }
                    if let Err(error) = window.set_focus() {
                        let app_error =
                            AppError::runtime(format!("Window cannot be focused: {error}"));
                        emit_backend_error(app, &app_error);
                        log::error!("{}", app_error);
                    }
                }
            }
        }
        TrayMenuItem::Quit => {
            app.exit(0);
        }
        TrayMenuItem::About => {
            log::info!("Open author website");
            if let Err(e) = app
                .opener()
                .open_url("https://anuradhawick.com", None::<&str>)
            {
                log::error!("Could not open author website {:?}", e);
            }
        }
        TrayMenuItem::Manager => {
            if let Err(err) = window_show_manager(app.clone()) {
                log::error!("Could not open manager: {}", err);
            }
        }
    }
}

pub fn handle_system_tray_icon_event(tray: &TrayIcon, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        position: PhysicalPosition { x, y },
        ..
    } = event
    {
        log::info!("system tray received a left click");
        let app = tray.app_handle();
        let Some(window) = app.get_webview_window("main") else {
            log::error!("Unable to get window");
            return;
        };

        let is_visible = match window.is_visible() {
            Ok(value) => value,
            Err(error) => {
                let app_error = AppError::runtime(format!("Unable to check visibility: {error}"));
                emit_backend_error(app, &app_error);
                log::error!("{}", app_error);
                return;
            }
        };

        if is_visible {
            if let Err(error) = window.hide() {
                let app_error = AppError::runtime(format!("Unable to hide window: {error}"));
                emit_backend_error(app, &app_error);
                log::error!("{}", app_error);
            }
            log::info!("window made invisible");
        } else {
            if let Err(error) = move_to_active_monitor(app, &window, x, y, false) {
                emit_backend_error(app, &error);
                log::error!("{}", error);
            }
            if let Err(error) = window.show() {
                let app_error = AppError::runtime(format!("Unable to show window: {error}"));
                emit_backend_error(app, &app_error);
                log::error!("{}", app_error);
            }
            if let Err(error) = window.set_focus() {
                let app_error = AppError::runtime(format!("Unable to focus window: {error}"));
                emit_backend_error(app, &app_error);
                log::error!("{}", app_error);
            }
            log::info!("window made visible");
        }
    }
}
