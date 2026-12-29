use gtk::prelude::GtkWindowExt;
use tauri::{AppHandle, Manager, WebviewWindow};
use url::Url;
use webkit2gtk::{
    gio::{self, prelude::ApplicationExt},
    glib::object::Cast,
    NotificationExt, NotificationPermissionRequest, PermissionRequestExt, SecurityOrigin,
    WebContextExt, WebViewExt,
};

use crate::{
    config::{APP_NAME, ICON_NAME, MAIN_WINDOW_LABEL},
    navigation,
};

fn initialize_outlook_permissions(context: &webkit2gtk::WebContext) {
    let origins = [
        SecurityOrigin::new("https", "outlook.cloud.microsoft", 443),
        SecurityOrigin::new("https", "outlook.office.com", 443),
        SecurityOrigin::new("https", "outlook.office365.com", 443),
    ];
    let origin_refs = origins.iter().collect::<Vec<_>>();
    context.initialize_notification_permissions(&origin_refs, &[]);
}

pub(crate) fn show_native(app: &AppHandle, title: &str, body: Option<&str>) {
    let notification = gio::Notification::new(title);
    notification.set_icon(&gio::ThemedIcon::new(ICON_NAME));

    if let Some(body) = body.filter(|body| !body.is_empty()) {
        notification.set_body(Some(body));
    }

    let application = app
        .get_webview_window(MAIN_WINDOW_LABEL)
        .and_then(|window| window.gtk_window().ok())
        .and_then(|window| window.application());

    match application {
        Some(application) => application.send_notification(None, &notification),
        None => eprintln!("failed to show Outlook notification: GTK application is not registered"),
    }
}

pub(crate) fn configure(
    window: &WebviewWindow,
    app: &AppHandle,
    initialize_permissions: bool,
) -> tauri::Result<()> {
    let app = app.clone();
    window.with_webview(move |platform_webview| {
        let webview = platform_webview.inner();

        if initialize_permissions {
            if let Some(context) = webview.context() {
                context.connect_initialize_notification_permissions(initialize_outlook_permissions);
                initialize_outlook_permissions(&context);
            }
        }

        webview.connect_permission_request(|webview, request| {
            if request
                .dynamic_cast_ref::<NotificationPermissionRequest>()
                .is_none()
            {
                return false;
            }

            let is_outlook = webview
                .uri()
                .and_then(|uri| Url::parse(uri.as_str()).ok())
                .is_some_and(|url| navigation::is_outlook(&url));

            if is_outlook {
                request.allow();
            } else {
                request.deny();
            }

            true
        });

        webview.connect_show_notification(move |_, web_notification| {
            let title = web_notification
                .title()
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| APP_NAME.into());
            let body = web_notification.body();
            show_native(&app, title.as_str(), body.as_deref());
            true
        });

        if initialize_permissions {
            // Initial permissions only apply to newly created web processes.
            webview.terminate_web_process();
        }
    })
}
