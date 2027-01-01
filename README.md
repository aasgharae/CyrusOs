# Cyrus Desktop

Cyrus is a Windows-first desktop workspace built with Rust, Tauri 2, TypeScript and Vite. The earlier Linux OS research and source tree are retained; active product development now focuses on an installable Windows desktop application.

## What is included in the Windows preview

- Cyrus home dashboard and navigation.
- Start menu with shortcuts to Cyrus modules and discovered Windows Start Menu applications.
- Cyrus taskbar with quick navigation, global search and local clock.
- Global search with `Ctrl+K` for Cyrus pages and indexed applications.
- File manager with Home, Desktop, Documents, Downloads, Pictures, Music and Videos shortcuts where present; folder navigation; back, forward, up and refresh; live folder filtering; safe new-folder creation; and opening selected files through Windows.
- Application catalog from user and shared Start Menu `.lnk` and `.url` shortcuts.
- System overview for Windows, host, CPU and memory.
- Read-only process monitor.
- Windows Settings hub using an explicit allowlist of official `ms-settings:` pages.

## Safety and product scope

Cyrus currently runs as a regular Windows application. It does not replace Explorer, change Winlogon or registry shell values, disable Windows components, install background services, or request administrator privileges. File creation is limited to a new child folder. Process monitoring is read-only. App launch is limited to Start Menu shortcuts.

This is a Windows desktop launcher preview, not yet a full replacement for the Windows shell. Advanced file operations, persisted app pins, native window/taskbar integration, notifications, accessibility and multi-monitor polish, automatic updates, code signing, and the optional shell mode remain separate milestones. Shell mode must retain a tested Explorer recovery route and must never be enabled silently.

## Build on Windows 11 x64

Prerequisites: Windows 11, Node.js 22, Rust stable with the MSVC toolchain, Microsoft C++ Build Tools, and WebView2 Runtime.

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

Every relevant push to `main` runs the Windows x64 pipeline. It builds the frontend, checks Rust, builds the NSIS installer, verifies the executable and installer outputs, and uploads a 14-day artifact named `cyrus-desktop-windows-x64-installer`.

[Windows build history](https://github.com/aasgharae/CyrusOs/actions/workflows/windows-desktop.yml)

## Repository layout

- `windows/` — Windows desktop application
- `docs/windows-desktop-v1.md` — Windows architecture, feature scope and release gates
- `boot/`, `kernel/`, `system/`, `runtime/`, `installer/`, `packages/` — retained Linux OS work and research

All current product changes are made directly on `main`.
