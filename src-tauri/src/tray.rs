use tauri::{
    menu::{AboutMetadataBuilder, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle,
};

use crate::{config::APP_NAME, notifications, windows};

pub(crate) fn create(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
    let refresh = MenuItem::with_id(app, "refresh", "Refresh", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "hide", "Hide", true, None::<&str>)?;
    let test_notification = MenuItem::with_id(
        app,
        "test-notification",
        "Show Test Notification",
        true,
        None::<&str>,
    )?;
    let devtools = MenuItem::with_id(
        app,
        "open-devtools",
        "Open Developer Tools",
        true,
        None::<&str>,
    )?;
    let debug = Submenu::with_items(app, "Debug", true, &[&test_notification, &devtools])?;
    let separator_before_about = PredefinedMenuItem::separator(app)?;
    let about = PredefinedMenuItem::about(
        app,
        Some("About"),
        Some(
            AboutMetadataBuilder::new()
                .name(Some(APP_NAME))
                .version(Some(app.package_info().version.to_string()))
                .authors(Some(vec!["SecureHive".to_string()]))
                .comments(Some("A native Linux wrapper for Outlook on the web."))
                .icon(app.default_window_icon().cloned())
                .build(),
        ),
    )?;
    let separator_before_quit = PredefinedMenuItem::separator(app)?;
    let quit_clear_storage = MenuItem::with_id(
        app,
        "quit-clear-storage",
        "Quit (Clear Storage)",
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &open,
            &refresh,
            &hide,
            &debug,
            &separator_before_about,
            &about,
            &separator_before_quit,
            &quit_clear_storage,
            &quit,
        ],
    )?;

    TrayIconBuilder::with_id("main-tray")
        .icon(
            app.default_window_icon()
                .cloned()
                .expect("application icon"),
        )
        .tooltip(APP_NAME)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => windows::show_main(app),
            "refresh" => windows::refresh_main(app),
            "hide" => windows::hide_main(app),
            "test-notification" => {
                notifications::show_native(app, APP_NAME, Some("Native notifications are working."))
            }
            "open-devtools" => windows::open_main_devtools(app),
            "quit-clear-storage" => windows::clear_storage_and_quit(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::toggle_main(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}
