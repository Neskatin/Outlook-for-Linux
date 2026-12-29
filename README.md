# Outlook for Linux

A Fedora-focused Tauri 2 desktop wrapper for
[Outlook on the web](https://outlook.cloud.microsoft/).

The application uses Fedora's system WebKitGTK runtime and adds desktop behavior
around Outlook:

- a single application instance;
- a system tray with open, refresh, hide, debug, about, and quit actions;
- close-to-tray behavior;
- native desktop notifications for new mail and appointment reminders;
- persisted window size and position;
- Outlook compose and message pop-outs opened as additional app windows;
- unrelated new-window links opened in the default browser;
- no Tauri IPC permissions exposed to remote Outlook content.

## Install on Fedora

Download the RPM from the
[latest release](https://github.com/Neskatin/Outlook-for-Linux/releases/latest)
and install it:

```bash
sudo dnf install ./outlook-for-linux-*.rpm
```

## Build from source

Install the build dependencies:

```bash
sudo dnf install \
  cargo \
  rust \
  clippy \
  rustfmt \
  webkit2gtk4.1-devel \
  openssl-devel \
  libappindicator-gtk3-devel \
  librsvg2-devel \
  file
```

Build and install the RPM:

```bash
./scripts/install-fedora.sh
```

The script installs Tauri CLI 2 when it is missing, builds an RPM, and asks
`dnf` to install the resulting package. Launch **Outlook for Linux** from the
desktop application menu or run:

```bash
outlook-for-linux
```

## Development

The repository intentionally has no Node.js dependency.

```bash
cargo install tauri-cli --version "^2" --locked
cargo tauri dev
```

Run Rust checks and tests with:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`make help` lists shortcuts for these commands; `make check` runs all checks.

In Outlook, keep **Settings > General > Notifications > Notifications in
Outlook** enabled for mail and calendar events. The app must remain running
(it may be hidden in the tray) for Outlook to receive events.

Use **Debug > Show Test Notification** in the tray menu to verify that the desktop
notification service accepts notifications from the app.
Use **Debug > Open Developer Tools** to open the WebKit inspector for the main
window in a separate window.

The technical design, security model, known constraints, and future work are in
[`.memory/design.md`](.memory/design.md).


## Open TODO's
* Push Notifications
* PDF Printing
