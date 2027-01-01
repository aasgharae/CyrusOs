# Cyrus Desktop

Cyrus is a lightweight Windows desktop workspace built with Rust, Tauri 2, TypeScript and Vite. The retained Linux OS research and source tree are not removed; active product development focuses on the Windows desktop application.

## Supported Windows targets

- Windows 10 version 22H2, x64 (primary Windows 10 target).
- Windows 11, x64.
- ARM64 is a later milestone, not part of the current installer.

The Tauri application uses the Windows WebView2 runtime. Windows 10 installations must have a supported WebView2 Runtime; the installer/runtime bootstrap flow should be verified on a clean Windows 10 22H2 machine before stable release. Windows 10 reached end of standard support in October 2025; users should keep the OS enrolled in applicable extended security updates where available.

## Features

- Home dashboard, navigation and Cyrus Start menu.
- Cyrus taskbar with quick navigation, global search and local clock.
- Global search with Ctrl+K for Cyrus pages and discovered Start Menu apps.
- File manager with common profile locations, drive listing, multiple tabs, navigation, back/forward/up/refresh, live filtering, safe new-folder creation, rename, copy, same-volume move, image thumbnails for JPG/JPEG/PNG/GIF/BMP/WebP and list/grid views. Video files currently show a video-type tile, not a decoded frame.
- Application catalog from user/shared Start Menu .lnk and .url shortcuts, with persistent app pinning in Cyrus Start.
- Native Windows notification-area tray menu; closing the normal app window hides it to the tray, where it can be reopened or exited.
- System overview and read-only process monitor.
- Windows Settings hub using an explicit allowlist of official ms-settings pages.
- Three lightweight appearance themes: Modern, Imperial and Persian Dark. The selected theme is stored locally and applied without downloading theme assets or starting additional processes.
- Optional per-user Cyrus shell integration with a saved Explorer shell setting and an emergency `--restore-shell` recovery path. It is opt-in and not activated by normal installation.

## Performance and safety

Cyrus runs as a regular user-mode Windows application and does not request administrator privileges for normal use. Optional shell integration changes only the current user's Custom User Interface policy value under HKCU after explicit confirmation; it backs up the previous value and provides a restore path. It does not modify HKLM or system-wide Winlogon settings. The current in-app taskbar/window surface is not yet a full implementation of every native Windows taskbar, notification-area, multi-monitor or window-management feature. File creation is limited to a new child folder. Copy refuses overwrites and rejects symbolic links; move currently supports same-volume operations only. Process monitoring is read-only. App launch is limited to Start Menu shortcuts.

Themes are CSS-only and share the same application runtime. They do not create extra windows, processes or background services. Cyrus is a desktop workspace and an initial reversible shell integration, not a replacement for the Windows kernel. It is not yet a certified production shell and no lower-memory-than-Windows claim is made.

## Build on Windows

Prerequisites: Windows 10 22H2 or Windows 11, Node.js 22, Rust stable with the MSVC toolchain, Microsoft C++ Build Tools, and WebView2 Runtime.

```powershell
cd windows
npm install
npm run tauri dev
```

Build an NSIS installer:

```powershell
npm run build
npm run tauri -- build --bundles nsis
```

## CI build

Relevant pushes to main run the Windows x64 pipeline. CI builds the frontend, checks Rust, builds the NSIS installer and uploads a 14-day artifact named cyrus-desktop-windows-x64-installer. The hosted CI build is not a substitute for interactive Windows 10 testing.

[Windows build history](https://github.com/aasgharae/CyrusOs/actions/workflows/windows-desktop.yml)

## Repository layout

- windows/ — Windows desktop application
- docs/windows-desktop-v1.md — architecture, support and release gates
- docs/windows-release-checklist.md — automated and manual release checks
- boot/, kernel/, system/, runtime/, installer/, packages/ — retained Linux OS work and research

All current product changes are made directly on main.
