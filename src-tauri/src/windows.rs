use std::sync::atomic::{AtomicU64, Ordering};

use gtk::prelude::WidgetExt;
use tauri::{
    webview::{NewWindowFeatures, NewWindowResponse},
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use url::Url;
use webkit2gtk::{
    gio::{self},
    glib::object::Cast,
    PolicyDecisionExt, PolicyDecisionType, ResponsePolicyDecision, ResponsePolicyDecisionExt,
    URIResponseExt, WebInspectorExt, WebViewExt, WebsiteDataManagerExtManual, WebsiteDataTypes,
};

use crate::{
    config::{APP_NAME, MAIN_WINDOW_LABEL, OUTLOOK_URL, OUTLOOK_USER_AGENT},
    navigation, notifications,
};

static NEXT_WINDOW_ID: AtomicU64 = AtomicU64::new(1);

fn popup_handler(
    app: AppHandle,
) -> impl Fn(Url, NewWindowFeatures) -> NewWindowResponse<tauri::Wry> + Send + 'static {
    move |url, features| {
        if navigation::is_allowed_in_app_window(&url) {
            match create_popup(&app, features) {
                Ok(window) => NewWindowResponse::Create { window },
                Err(error) => {
                    eprintln!("failed to create Outlook popup window: {error}");
                    NewWindowResponse::Deny
                }
            }
        } else {
            let _ = open::that_detached(url.as_str());
            NewWindowResponse::Deny
        }
    }
}

fn create_popup(app: &AppHandle, features: NewWindowFeatures) -> tauri::Result<WebviewWindow> {
    let id = NEXT_WINDOW_ID.fetch_add(1, Ordering::Relaxed);
    let label = format!("outlook-window-{id}");
    let blank_url = Url::parse("about:blank").expect("about:blank must be valid");

    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::External(blank_url))
        .title(APP_NAME)
        .user_agent(OUTLOOK_USER_AGENT)
        .inner_size(1100.0, 760.0)
        .min_inner_size(640.0, 480.0)
        .on_new_window(popup_handler(app.clone()))
        .on_document_title_changed(|window, title| {
            if !title.is_empty() {
                let _ = window.set_title(&title);
            }
        })
        .window_features(features)
        .build()?;
    restrict_top_level_navigation(&window, navigation::is_allowed_in_app_window)?;
    notifications::configure(&window, app, false)?;
    close_on_script_request(&window)?;
    Ok(window)
}

/// Restricts the documents a window may display to `policy`.
///
/// Tauri's `on_navigation` cannot be used for this on Linux: wry applies it to
/// every WebKit navigation action, including subframes, and WebKitGTK does not
/// say whether a navigation action targets the main frame. That blocks Outlook
/// add-ins, which run in iframes served from their publishers' own origins.
/// The response policy decision does identify the main frame's main resource,
/// so the top-level document is rejected there, before it is committed.
/// Subframes remain subject to WebKit's normal web security model.
///
/// The handler is attached synchronously because Tauri runs `with_webview`
/// directly when called on the main thread, where windows are created.
fn restrict_top_level_navigation(
    window: &WebviewWindow,
    policy: fn(&Url) -> bool,
) -> tauri::Result<()> {
    window.with_webview(move |platform_webview| {
        platform_webview
            .inner()
            .connect_decide_policy(move |_, decision, decision_type| {
                if decision_type != PolicyDecisionType::Response {
                    return false;
                }
                let Some(response_decision) = decision.dynamic_cast_ref::<ResponsePolicyDecision>()
                else {
                    return false;
                };
                if !response_decision.is_main_frame_main_resource() {
                    return false;
                }

                let allowed = response_decision
                    .response()
                    .and_then(|response| response.uri())
                    .is_some_and(|uri| navigation::permits_uri(policy, &uri));
                if allowed {
                    return false;
                }

                decision.ignore();
                true
            });
    })
}

/// Closes a popup window when its page calls `window.close()`, for example
/// after Outlook sends a message from a pop-out compose window. wry handles
/// that request by destroying only the WebKit view, which disconnects every
/// later `close` handler and would leave an empty native window behind. The
/// GTK `destroy` signal is still emitted at that point, so the host closes the
/// Tauri window from there.
fn close_on_script_request(window: &WebviewWindow) -> tauri::Result<()> {
    let window_for_webview = window.clone();
    window.with_webview(move |platform_webview| {
        let webview = platform_webview.inner();
        let label = window_for_webview.label().to_owned();
        webview.connect_close(move |_| eprintln!("[debug] close signal: {label}"));
        webview.connect_destroy(move |_| {
            eprintln!("[debug] destroy signal: {}", window_for_webview.label());
            if let Err(error) = window_for_webview.close() {
                eprintln!("failed to close Outlook popup window: {error}");
            }
        });
    })
}

/// Keeps the WebKit inspector in its own window. WebKit decides whether to dock
/// the inspector only after its frontend has loaded, so a detach request made
/// before that point is overridden. Detaching from an idle callback after each
/// `attach` request moves the inspector into a separate window instead.
fn keep_devtools_detached(window: &WebviewWindow) -> tauri::Result<()> {
    window.with_webview(|platform_webview| {
        let Some(inspector) = platform_webview.inner().inspector() else {
            return;
        };
        inspector.connect_attach(|inspector| {
            let inspector = inspector.clone();
            webkit2gtk::glib::idle_add_local_once(move || inspector.detach());
            false
        });
    })
}

pub(crate) fn create_main(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let outlook_url = Url::parse(OUTLOOK_URL).expect("OUTLOOK_URL must be valid");
    let blank_url = Url::parse("about:blank").expect("about:blank must be valid");

    let window = WebviewWindowBuilder::new(app, MAIN_WINDOW_LABEL, WebviewUrl::External(blank_url))
        .title(APP_NAME)
        .user_agent(OUTLOOK_USER_AGENT)
        .inner_size(1280.0, 820.0)
        .min_inner_size(800.0, 600.0)
        .center()
        .visible(false)
        .on_new_window(popup_handler(app.clone()))
        .build()?;
    restrict_top_level_navigation(&window, navigation::is_internal)?;
    notifications::configure(&window, app, true)?;
    keep_devtools_detached(&window)?;
    window.navigate(outlook_url)?;
    Ok(window)
}

pub(crate) fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub(crate) fn hide_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.hide();
    }
}

pub(crate) fn refresh_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.eval("location.reload()");
    }
}

pub(crate) fn open_main_devtools(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        window.open_devtools();
    }
}

pub(crate) fn toggle_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            show_main(app);
        }
    }
}

pub(crate) fn clear_storage_and_quit(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        app.exit(0);
        return;
    };
    let app_for_webview = app.clone();

    let result = window.with_webview(move |platform_webview| {
        let webview = platform_webview.inner();
        let Some(data_manager) = webview.website_data_manager() else {
            app_for_webview.exit(0);
            return;
        };
        let app_for_clear = app_for_webview.clone();

        data_manager.clear(
            WebsiteDataTypes::ALL,
            webkit2gtk::glib::TimeSpan::from_microseconds(0),
            None::<&gio::Cancellable>,
            move |result| {
                if let Err(error) = result {
                    eprintln!("failed to clear Outlook storage: {error}");
                }
                app_for_clear.exit(0);
            },
        );
    });

    if let Err(error) = result {
        eprintln!("failed to access Outlook storage: {error}");
        app.exit(0);
    }
}
