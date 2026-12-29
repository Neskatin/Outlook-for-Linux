<div align="center">

<img src="src-tauri/icons/128x128.png" alt="Outlook for Linux icon" width="96">

# Outlook for Linux

[Outlook on the web](https://outlook.cloud.microsoft/) as a Fedora desktop application.

[Install](#install) · [Usage](#usage) · [Limitations](#limitations) · [Development](#development)

</div>

Outlook for Linux is a small [Tauri 2](https://tauri.app/) application that runs
Outlook on the web in its own window, using Fedora's WebKitGTK. It is an
unofficial project and is not affiliated with Microsoft.

> [!IMPORTANT]
> Passkeys and security keys do not work, and there are no notifications while
> the app is closed. See [Limitations](#limitations) before installing.

## Features

- **System tray:** closing the window keeps Outlook running in the tray.
- **Desktop notifications:** new mail and appointment reminders while the app is
  running.
- **Pop-outs:** compose and message windows open as separate app windows.
- **External links:** links to other sites open in your default browser.
- **Single instance:** launching the app again focuses the existing window.
- **Window state:** size and position are restored on the next start.
- **Isolation:** Outlook and Microsoft sign-in pages have no access to the app's
  native functions, and the app never handles your credentials.

## Install

Download the RPM from the
[latest release](https://github.com/Neskatin/Outlook-for-Linux/releases/latest)
and install it:

```bash
sudo dnf install ./outlook-for-linux-*.rpm
```

The RPM is built on Fedora 44 and is not signed. To update, install the RPM of a
newer release the same way.

## Usage

Launch **Outlook for Linux** from the application menu or run `outlook-for-linux`.

Left-click the tray icon to show or hide the window. Its menu contains:

| Entry | Action |
| --- | --- |
| **Open** / **Hide** | Show or hide the main window |
| **Refresh** | Reload Outlook |
| **Debug > Show Test Notification** | Check that desktop notifications work |
| **Debug > Open Developer Tools** | Open the WebKit inspector |
| **About** | Show the app version |
| **Quit (Clear Storage)** | Delete the local session and data, then quit |
| **Quit** | Quit the app |

GNOME may need an AppIndicator extension to show the tray icon. Without it,
launch the app again to bring back a hidden window.

### Notifications

1. In Outlook, enable **Settings > General > Notifications > Notifications in
   Outlook** for mail and calendar.
2. Keep the app running. It can be hidden in the tray.

If nothing appears, use **Debug > Show Test Notification** to check whether your
desktop accepts notifications from the app.

## Limitations

The first two limitations come from WebKitGTK, the system web engine. They were
last checked with WebKitGTK 2.54.5.

### Passkeys and security keys

WebKitGTK does not support WebAuthn, so you cannot sign in with a passkey or a
FIDO2 security key, such as a YubiKey.

- **Workaround:** choose another sign-in method that your account allows, such as
  an authenticator app approval or a one-time code.
- **No workaround:** if your organization requires a passkey or security key, you
  cannot sign in with this app. Use Outlook in a browser that supports them.

Upstream status: [WebKit bug 205350](https://bugs.webkit.org/show_bug.cgi?id=205350).

### Web Push

WebKitGTK does not provide the Push API to this app, so Outlook cannot wake it to
deliver a notification. Notifications only arrive while the app is running and
stop after you choose **Quit**.

- **Workaround:** close the window instead of quitting, so the app stays in the
  tray.

### PDF printing

Printing PDFs is not supported yet.

## Development

The app is written in Rust and has no Node.js dependency. Building it requires
Rust 1.97 or newer.

### Prerequisites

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
cargo install tauri-cli --version "^2" --locked
```

### Commands

| Command | Action |
| --- | --- |
| `make dev` | Run the app in development |
| `make check` | Check formatting, run Clippy, and run the tests |
| `make rpm` | Build the RPM into `target/release/bundle/rpm/` |
| `make install` | Build the RPM and install it with `dnf` |

Run `make help` to list all commands.

The architecture, security model, and release checklist are in the
[technical design](.memory/design.md). See [CONTRIBUTING.md](CONTRIBUTING.md)
before opening a pull request.

## License

[MIT](LICENSE)

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for the changes in each release.
