mod config;
mod navigation;
mod notifications;
mod tray;
mod windows;

use gtk::prelude::GtkSettingsExt;
use tauri::WindowEvent;
use webkit2gtk::gio::{self, prelude::SettingsExt};

fn apply_system_color_scheme() {
    let Some(settings) = gtk::Settings::default() else {
        return;
    };

    let interface_settings = gio::Settings::new("org.gnome.desktop.interface");
    let prefers_dark = interface_settings.string("color-scheme") == "prefer-dark";
    settings.set_gtk_application_prefer_dark_theme(prefers_dark);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            windows::show_main(app);
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            apply_system_color_scheme();

            let window = windows::create_main(app.handle())?;
            tray::create(app.handle())?;
            window.show()?;
            window.set_focus()?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == config::MAIN_WINDOW_LABEL {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run Outlook for Linux");
}
