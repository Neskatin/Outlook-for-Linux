# Changelog - Outlook for Linux

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/).

## [Unreleased]

### Changed

- Moved the project from Azure DevOps to GitHub. Fedora RPMs are now published
  as GitHub releases.
- Updated all dependencies, including Tauri 2.13 and the GTK and WebKitGTK
  bindings. Building from source now requires Rust 1.97.

### Fixed

- Fixed external link handling, add-in data loading, and closing pop-outs after
  a message is sent.

## [1.0.0] - 2026-07-31

### Added

- Initial Fedora release of the Tauri 2 desktop wrapper for Outlook on the web.
- Added single-instance handling, close-to-tray behavior, tray controls, and
  persistent window size and position.
- Added native desktop notifications for Outlook mail and calendar events,
  including a tray action for testing notification delivery.
- Added managed app windows for Outlook compose and message pop-outs, with
  unrelated links opening in the default browser.
- Added Fedora RPM packaging, desktop integration, application icons, and build
  and installation scripts.

### Security

- Restricted in-app navigation and notification permissions to required HTTPS
  Microsoft and Outlook origins.
- Kept remote Outlook content outside the Tauri IPC boundary by exposing no
  capabilities or custom commands.
