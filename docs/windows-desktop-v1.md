# Cyrus Desktop — Windows-first desktop workspace

Cyrus Desktop is a user-mode desktop workspace for Windows 10 and Windows 11. It includes an optional per-user Cyrus Shell mode for Windows Pro/Home editions using the documented Custom User Interface policy. The default installation does not activate shell replacement.

## Supported targets

- Windows 10 version 22H2 x64.
- Windows 11 x64.
- ARM64 is a later milestone.

The application depends on WebView2. A supported WebView2 Runtime must be present or installed through the installer flow. The minimum Windows 10 baseline and clean-install behavior must be confirmed on a real Windows 10 22H2 test machine. CI compilation alone does not certify runtime compatibility.

## Included surfaces

- Fullscreen-capable Cyrus shell window, Home workspace, Cyrus Start menu and custom bottom taskbar.
- Desktop shortcut/file listing from the current user's and Public Desktop folders.
- Taskbar power menu for lock, sign out, restart and shutdown.
- Global keyboard-first search (Ctrl+K) across Cyrus pages and discovered Start Menu shortcuts.
- File manager with common profile locations, This PC drive listing, multiple tabs, folder navigation, back/forward/up, refresh, live filtering, safe folder creation, rename, copy, move, Recycle Bin deletion, image thumbnails for JPG/JPEG/PNG/GIF/BMP/WebP, selected-item preview pane, list/grid views and default-handler file opening. Copy refuses to overwrite existing items and rejects symbolic links. Cross-volume moves fall back to copy followed by moving the source into the Windows Recycle Bin; if source recycling fails, the copied destination is removed. Video files currently show metadata and a video-type tile; frame extraction is not yet implemented.
- Start Menu shortcut discovery and launching through the Windows shell-open handler, without requiring Explorer to act as the launcher.
- Application catalog sourced from user/shared Start Menu .lnk and .url shortcuts.
- System overview and read-only process monitor.
- Windows Settings hub using an explicit allowlist of official ms-settings pages.
- Three CSS-only themes: Modern, Imperial and Persian Dark. Theme selection is saved locally and does not add background services or processes.
- Persistent user-pinned Start Menu shortcuts and a native Windows notification-area tray menu. Closing the regular app window hides it to the tray; the tray menu can reopen or exit Cyrus.

## Performance principles

- Keep one application window and one shared UI runtime for all themes.
- Do not load decorative image packs or theme-specific assets by default.
- Keep periodic work limited to visible features; avoid unnecessary background polling.
- Measure startup, idle memory, CPU and navigation latency on both Windows targets before making comparative performance claims.

## Safety boundary

Cyrus runs without administrator privileges by default. File creation is limited to creating a new child folder in the currently browsed directory. Existing files are not overwritten or deleted. Application launch is limited to discovered Start Menu shortcuts. Process monitoring is read-only. Settings links are allowlisted. The optional shell integration writes only the current user's Custom User Interface policy value under HKCU and saves the previous value for restoration. It does not modify HKLM, Winlogon system-wide settings, system files or other accounts. Activation requires an explicit in-app confirmation. The shell host starts Explorer if Cyrus exits, as a session fallback. Opening ordinary files, folders, shortcuts and Settings URIs uses the Windows default shell handler; Explorer is retained only as a recovery/fallback path. The current taskbar and window manager are implemented inside the Cyrus application and do not yet provide every native Windows taskbar feature. A basic notification-area tray menu is present, but full native notification-center and tray-icon hosting is not implemented.

## Build and verification

Run from the windows directory:

```powershell
npm install
npm run build
npm run tauri -- build --bundles nsis
```

The Windows CI workflow builds the x64 application and NSIS installer. A real Windows 10 22H2 and Windows 11 smoke test is required before stable release.

## Later milestones

- Recycle-bin integration, cross-volume move with verified rollback, richer file conflict/undo workflows.
- Video frame thumbnails, tabs, breadcrumb navigation, selected-item preview pane and richer metadata.
- Native application icons and richer shortcut metadata.
- Native taskbar/window management, multi-window tracking, multi-monitor placement and full notification-area integration beyond the basic tray menu.
- Expand shell mode with native window management, desktop icons, multi-monitor behavior, notification integration, accessibility and sleep/resume testing. The current shell host is an initial reversible integration, not yet a certified production shell.
- Signed installer, update channel and rollback.


## Verification status

The previous Windows CI run on commit `a4a635b46cd4c3c42b66ea7317e5b64d62b67645` failed in Rust compilation because of an invalid backslash character literal in rename validation. That source error has been corrected on `main`. Subsequent changes add rollback cleanup for failed copies, Recycle Bin support, a cross-volume move fallback, a selected-item preview pane, and a bounded thumbnail cache. The new commit must pass Windows CI before any installer is considered verified. No claim of production-shell readiness is made until real-device smoke tests cover shell activation/recovery, sleep/resume, multiple monitors, and WebView2 runtime behavior.
