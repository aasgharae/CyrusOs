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
- File manager with common profile locations, navigation, back/forward/up/refresh, live filtering, safe new-folder creation and opening files through Windows.
- Application catalog from user/shared Start Menu .lnk and .url shortcuts.
- System overview and read-only process monitor.
- Windows Settings hub using an explicit allowlist of official ms-settings pages.
- Three lightweight appearance themes: Modern, Imperial and Persian Dark. The selected theme is stored locally and applied without downloading theme assets or starting additional processes.

## Performance and safety

Cyrus runs as a regular user-mode Windows application. It does not replace Explorer, change Winlogon or registry shell values, disable Windows components, install background services, or request administrator privileges. File creation is limited to a new child folder. Process monitoring is read-only. App launch is limited to Start Menu shortcuts.

Themes are CSS-only and share the same application runtime. They do not create extra windows, processes or background services. Cyrus is a companion desktop workspace, not a replacement for the Windows kernel or a claim that the entire Windows OS uses less memory.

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
