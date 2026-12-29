# Outlook for Linux: Technical Design

Status: implemented baseline  
Target: Fedora Workstation, Tauri 2, WebKitGTK 4.1  
Last updated: 2026-12-29

## 1. Purpose

Outlook for Linux presents `https://outlook.cloud.microsoft/` in a dedicated
desktop window and adds the lifecycle behavior expected from a native mail
client. It does not reimplement Outlook, access Microsoft Graph, proxy traffic,
or collect credentials.

The application is intentionally a small Rust host around the system webview.
There is no JavaScript application and no Node.js runtime or sidecar.

## 2. Goals

- Install as an RPM on Fedora and appear in the desktop application menu.
- Keep one running instance and focus it when launched again.
- Preserve the window's size and position between sessions.
- Continue running in the system tray when the window is closed.
- Forward Outlook mail and calendar web notifications to the desktop.
- Provide tray actions for showing, reloading, and explicitly quitting.
- Preserve Outlook's web authentication, cookies, service workers, uploads, and
  downloads through WebKitGTK's persistent data store.
- Keep remote web content outside the Tauri IPC trust boundary.
- Use Fedora's maintained WebKitGTK package so browser security updates arrive
  through normal system updates.

## 3. Non-goals

- Offline mail synchronization beyond Outlook's own web capabilities.
- Exchange, IMAP, SMTP, or Microsoft Graph integration.
- Reading message content from Rust.
- Modifying Outlook's DOM, injecting scripts, hiding UI, or spoofing browser
  identity.
- Registering as the operating system's `mailto:` handler in the baseline.
- Automatic application updates; the RPM is managed by `dnf`.

## 4. Architecture

```text
GNOME/KDE desktop
  |
  +-- RPM desktop entry -> outlook-for-linux
                           |
                           +-- Tauri/Rust process
                               +-- lifecycle and tray
                               +-- single-instance DBus service
                               +-- window-state persistence
                               |
                               +-- WebKitGTK webview
                                   +-- Outlook web application
                                   +-- Microsoft sign-in
                                   +-- WebKit cookie/data store
```

`src-tauri/src/lib.rs` owns all trusted behavior. It creates the main webview
programmatically because this allows navigation decisions to remain in Rust.
`src-tauri/tauri.conf.json` defines application identity and RPM metadata but
does not create a window.

The local `web/index.html` is only a build resource and offline fallback. The
normal main window starts at the remote Outlook URL.

## 5. Security Model

### Trust boundaries

The Rust host is trusted. Everything rendered by the remote webview, including
Outlook and Microsoft login pages, is untrusted remote content.

The Tauri capability list is explicitly empty. No capability contains a
`remote.urls` entry. Consequently remote pages cannot invoke Tauri core or
plugin commands, read local files, execute processes, manipulate the tray, or
call custom Rust commands.

No custom Tauri commands are registered. Native functions are driven by Rust
window/tray events rather than JavaScript IPC.

### Navigation policy

Top-level navigation is limited to HTTPS Microsoft and Microsoft 365 origins
required by Outlook and Microsoft authentication. Plain HTTP, unrelated hosts,
and deceptive suffixes such as `microsoft.com.example.com` are rejected.

The initial policy allows:

- the exact Outlook hosts;
- `login.microsoftonline.com`, `login.live.com`, and `account.microsoft.com`;
- HTTPS subdomains of `microsoft.com`, `microsoftonline.com`, `office.com`, and
  `office365.com`.

This allowlist is deliberately broader than one Outlook hostname because
Microsoft distributes authentication and Office workloads across multiple
first-party origins. It should be narrowed when production telemetry identifies
the complete stable set of required top-level navigation hosts.

The policy applies to the top-level document only. Subframes are not
allowlisted because Outlook add-ins run in iframes served from their
publishers' own HTTPS origins; they stay isolated by WebKit's same-origin
policy and have no Tauri IPC access. WebKitGTK does not tell a navigation
action whether it targets the main frame, and wry applies Tauri's
`on_navigation` to every frame. The host therefore enforces the policy in its
own `decide-policy` handler on the main frame's main-resource response, which
the response decision identifies explicitly. A rejected top-level document is
discarded before it commits, so the current page stays loaded. Because the
check runs on the response, a rejected request has already reached its server,
and only the final URL after redirects is checked.

Links that Outlook requests in the same top-level webview and that fail this
policy are blocked. New-window requests for allowed Microsoft origins create
managed app windows related to the opener webview. The popup policy also accepts
the initial `about:blank` document used by Outlook compose and message pop-outs;
subsequent navigation remains restricted to allowed Microsoft origins.
When a popup page calls `window.close()`, such as after a pop-out message is
sent, the Rust host closes the whole popup window because wry otherwise only
destroys its webview and leaves an empty native window open.
New-window requests for unrelated origins are denied in the webview and opened
in the user's default browser by the Rust host.

### Credentials and session data

The application never receives credentials. Microsoft sign-in is rendered by
WebKitGTK and HTTPS requests go directly to Microsoft. Cookies, IndexedDB,
caches, and service workers live in the webview data directory managed by
Tauri/WebKitGTK under the user's application data.

Signing out of Outlook does not necessarily erase all local webview storage.
An explicit "clear local data" feature is deferred because accidental deletion
would be destructive; if added, it must require confirmation while the window
is signed out.

### Webview updates

Tauri uses the operating system webview on Linux. The RPM depends on WebKitGTK,
and users must apply Fedora security updates. The app does not bundle a browser
engine.

## 6. Native Behavior

### Lifecycle

- Startup creates one `main` webview window and one tray icon.
- Outlook compose and message pop-outs create additional native app windows.
- Launching a second process signals the first over DBus, focuses its window,
  and exits.
- Closing the window prevents process exit and hides the window.
- Choosing **Quit** in the tray terminates the process normally.
- Left-clicking the tray icon toggles window visibility.
- Window size and position are restored by `tauri-plugin-window-state`.

### Outlook web features

WebKitGTK provides the network stack, cookie persistence, file chooser, and
download behavior used by Outlook. The Rust host approves WebKit notification
permission only for Outlook origins before the Outlook web process starts.
WebKit notification payloads are forwarded through GIO's notification API using
the registered GTK application ID. The RPM includes a matching desktop entry so
the desktop shell can authenticate and associate notifications with the app.
Other website permission requests are not approved by this bridge, remote
content receives no Tauri IPC capability, and the host does not inspect
Outlook's DOM. A tray action sends a test notification through the same native
delivery path.

The tray **Debug > Open Developer Tools** action opens the WebKit inspector for
the main window in its own window; docking requests are undone so the
inspector never covers Outlook. Tauri's `devtools` feature is enabled so this also works in
release builds. The inspector is a local, user-initiated tool; it is not
reachable from remote content and does not add IPC capabilities.

### Desktop integration

The Tauri bundler generates an RPM, executable, application icon, and desktop
entry. The cross-platform application category is `Productivity`, which Tauri
maps to the freedesktop `Office` category on Linux.

GNOME may hide legacy tray icons unless an AppIndicator extension is installed.
The application remains usable from the desktop launcher when no tray surface
is visible, but close-to-tray can then make the window less discoverable. A
future preference should allow "quit on close" for such environments.

## 7. Build and Packaging

Required Fedora development packages are documented in `README.md`. The build
is Rust-only:

```bash
cargo tauri build --bundles rpm
```

The RPM is emitted below `target/release/bundle/rpm/`. The installer script
installs Tauri CLI 2 if needed, builds the package, and installs it using `dnf`.

Pushes to `main` that change package-affecting files run
`.github/workflows/deployment.yml`. It calculates the version with GitVersion,
builds the RPM, tags the commit, and publishes the RPM as a GitHub release. The
RPM is not signed.

The application identifier is `ch.securehive.outlook`; changing it after release
would create a second application identity and a separate webview data store.

## 8. Testing Strategy

Automated tests cover the navigation policy's accepted and rejected origins.
CI runs formatting, Clippy with warnings denied, unit tests, and an RPM build in
a container of the oldest supported Fedora release
(`.github/workflows/build-rust.yml`). Raise the container version when that
release reaches end of life. The nightly run also audits `Cargo.lock`.

Manual release checks:

1. Install the RPM on a clean Fedora user account.
2. Sign in with personal and organizational Microsoft accounts, including MFA.
3. Restart the application and confirm the session persists.
4. Compose mail, attach a file, download an attachment, and open a message link.
   Open an Outlook add-in and confirm its task pane loads its data.
5. Verify calendar, contacts, search, and account switching.
6. Close and restore from the tray on GNOME and KDE.
7. Launch the desktop entry twice and verify only one window remains.
8. Resize/move the window, quit, reopen, and verify restoration.
9. Confirm rejected non-Microsoft top-level navigation cannot replace Outlook.
10. Upgrade and remove the RPM and verify expected user-data retention.
11. Enable Outlook mail and calendar notifications, then verify new-message and
    appointment-reminder notifications while the main window is visible and
    hidden in the tray.

## 9. Known Constraints and Follow-up

- Microsoft can change login hosts or block embedded webviews. The wrapper must
  not work around Microsoft security controls; revise the allowlist or document
  browser fallback when this occurs.
- New-window authentication and unrelated external links need end-to-end checks
  on every supported Fedora/WebKitGTK release.
- Unread count and badge integration are unavailable without either DOM
  injection or a Microsoft Graph integration. Graph is preferable but requires
  an Azure application registration and explicit OAuth scopes.
- Native `mailto:` handling requires deep-link registration and a reliable way
  to route compose parameters without granting remote pages Tauri privileges.
- Passkeys and FIDO2 security keys do not work because WebKitGTK does not
  implement WebAuthn (WebKit bug 205350, checked with 2.54.5). Accounts that
  require them cannot sign in.
- Web Push is unavailable because WebKitGTK disables the Push API by default
  (checked with 2.54.5). Notifications stop when the application quits.
- Background notifications depend on Outlook remaining active and the desktop
  notification service being enabled.
- Wayland compositor behavior, tray availability, and WebKit media permissions
  vary across Fedora desktop environments.

## 10. Decision Record

### ADR-001: Use the system webview

Accepted. This is Tauri's Linux model, reduces package size, and delegates
browser security maintenance to Fedora.

### ADR-002: Expose no Tauri APIs to Outlook

Accepted. Remote mail content is a high-value and frequently changing attack
surface. Native behavior can be implemented in Rust without remote IPC.

### ADR-003: Use RPM rather than AppImage as the primary artifact

Accepted. RPM integrates with Fedora's dependency management, desktop menus,
and upgrades. An AppImage can be added as a secondary portable artifact later.

### ADR-004: Do not inject JavaScript into Outlook

Accepted. DOM hooks are brittle, can violate content security assumptions, and
would make Outlook content part of the native trust boundary.
