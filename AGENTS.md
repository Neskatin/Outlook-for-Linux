# AGENTS.md

## Project Overview

Read `README.md` for user-facing setup and `.memory/design.md` for the technical
design and security rationale before changing application behavior.

## Repository Map

- `src-tauri/src/lib.rs`: application setup, plugins, and close-to-tray behavior.
- `src-tauri/src/windows.rs`: main and popup webviews, window lifecycle, and
  storage clearing.
- `src-tauri/src/navigation.rs`: trusted Microsoft-origin and popup navigation
  policy. Its unit tests are the primary policy specification.
- `src-tauri/src/notifications.rs`: WebKit notification permission checks and
  GIO desktop notification forwarding.
- `src-tauri/src/tray.rs`: tray menu construction and event handling.
- `src-tauri/src/config.rs`: application identity, Outlook URL, and user agent.
- `src-tauri/tauri.conf.json`: Tauri identity, security, and RPM bundle metadata.
- `web/index.html`: build resource and offline fallback only. The normal window
  loads the remote Outlook URL.
- `src-tauri/linux/`: Linux desktop integration files.
- `design/`: source artwork. Generated PNG icons belong in `src-tauri/icons/`.
- `scripts/`: icon generation and Fedora RPM installation helpers.

- `.github/workflows/`: `build-rust.yml` is the shared lint, test, and RPM build
  called by `pr.yml`, `nightly.yml`, and `deployment.yml`.
- `Makefile`: shortcuts for the commands below; run `make help`.

Some root dotfiles are shared with .NET repositories and contain unused .NET
sections. `dotnet-tools.json` only pins GitVersion. The Cargo workspace and
Tauri configuration are authoritative for this application.

## Development Environment

The supported development target is Fedora Linux. Native builds require Rust,
Cargo, Clippy, rustfmt, WebKitGTK 4.1 development headers, OpenSSL development
headers, AppIndicator GTK3 development headers, librsvg development headers,
and `file`. The exact Fedora package installation command is in `README.md`.

Install Tauri CLI 2 when it is not already available:

```bash
cargo install tauri-cli --version "^2" --locked
```

Do not add npm, pnpm, yarn, a JavaScript framework, or a frontend build step
unless the project requirements explicitly change.

## Common Commands

Run the application in development:

```bash
cargo tauri dev
```

Run the standard validation suite from the repository root (or `make check`):

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Build the Fedora package:

```bash
cargo tauri build --bundles rpm
```

The RPM is written below `target/release/bundle/rpm/`. The following helper
builds and installs or reinstalls it with `dnf`:

```bash
./scripts/install-fedora.sh
```

Regenerate PNG icons only after changing `design/icon.svg`:

```bash
./scripts/generate-icons.sh
```

This requires ImageMagick. Commit the regenerated PNG files with the source SVG.

## Implementation Rules

- Keep trusted desktop behavior in Rust and modules narrowly scoped to their
  current responsibilities.
- Use the existing Tauri, GTK, WebKitGTK, GIO, and `url` APIs instead of parsing
  URLs or platform data with ad hoc string operations.
- Preserve the single-instance, close-to-tray, popup-window, window-state, and
  persistent-session behavior unless a task explicitly changes it.
- Treat errors at fallible UI/platform boundaries deliberately. Recoverable
  tray and window actions may log and continue; startup failures should be
  propagated rather than silently ignored.
- Keep the minimum supported Rust version in `src-tauri/Cargo.toml` in mind. Do
  not use language or standard-library features newer than `rust-version`
  without intentionally updating that requirement.
- Follow `rustfmt`; avoid unrelated refactors and generated-file churn.

## Security Invariants

Remote Outlook and Microsoft login pages are untrusted content. Changes must
preserve these boundaries:

- Keep `app.security.capabilities` empty in `src-tauri/tauri.conf.json`.
- Do not expose Tauri commands, plugin APIs, filesystem access, shell access,
  or custom IPC to remote pages.
- Do not inject scripts into Outlook or inspect/modify its DOM. The existing
  trusted tray-triggered reload is not an invitation to add page integration.
- Keep normal top-level navigation restricted to required HTTPS Microsoft
  origins. External popup links must open in the system browser.
- Allow `about:blank` only where required to bootstrap managed Outlook popup
  windows; subsequent popup navigation remains allowlisted.
- Grant web notification permission only to the explicit Outlook origins.
- Never log credentials, cookies, tokens, message content, or other account
  data.
- Do not weaken an allowlist to fix a login or navigation issue without adding
  focused tests and documenting why the new origin is required.
- Do not work around Microsoft authentication or embedded-browser security
  controls.

## Tests and Verification

Add or update unit tests for pure Rust logic. In particular, every navigation
policy change must include accepted and rejected URL cases, including scheme,
hostname-boundary, and deceptive-suffix cases.

Before finishing a Rust change, run the full standard validation suite. For
platform or webview behavior, also run `cargo tauri dev` when the required Linux
desktop environment is available and report any manual checks that could not be
performed.

Changes to windows, authentication navigation, notifications, downloads,
storage, tray lifecycle, desktop integration, or RPM metadata need focused
manual verification. Use the release checklist in `.memory/design.md` when the
change affects more than one of those areas.

## Metadata and Documentation

- Keep the package version in `src-tauri/Cargo.toml` and the application version
  in `src-tauri/tauri.conf.json` synchronized when changing versions. Released
  RPMs get their version from GitVersion in `deployment.yml` instead.
- Keep the Fedora build dependencies in `README.md` and
  `.github/workflows/build-rust.yml` synchronized.
- Treat `ch.securehive.outlook` as a stable application identity; changing it
  creates a different desktop identity and webview data store.
- Keep executable names, desktop entry fields, icon names, and Tauri bundle
  metadata aligned when renaming user-visible application details.
- Update `README.md` for user-visible behavior, prerequisites, or commands.
- Update `.memory/design.md` when architecture, security boundaries, supported
  behavior, constraints, or release verification steps change.
- Do not copy stale .NET product names into new documentation or release notes.

## PR

- When I ask for a PR Template, use the one in `.github/pull_request_template.md`.
- The summary should be as short and concise as possible.
- Remove unneeded parts. Do not add unnecessary details.
- Do NOT remove the checkbox list items which are not checked.
- Check GitVersion.yml file for versioning information and the version-bump message.
- Print me the PR template filled out as markdown so I can copy and paste it into the PR.
- Print me also an title for the PR in lower case.
- Do NOT compile or test the project to fill out the template.
