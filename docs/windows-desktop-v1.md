# Cyrus Desktop — Windows-first desktop workspace

Cyrus Desktop is a user-mode desktop workspace for Windows 10 and Windows 11. It is intentionally shipped as a normal application first; it does not replace Explorer, Winlogon, the Windows shell or system files.

## Supported targets

- Windows 10 version 22H2 x64.
- Windows 11 x64.
- ARM64 is a later milestone.

The application depends on WebView2. A supported WebView2 Runtime must be present or installed through the installer flow. The minimum Windows 10 baseline and clean-install behavior must be confirmed on a real Windows 10 22H2 test machine. CI compilation alone does not certify runtime compatibility.

## Included surfaces

- Home dashboard, Cyrus Start menu and bottom taskbar.
- Global keyboard-first search (Ctrl+K) across Cyrus pages and discovered Start Menu shortcuts.
- File manager with common profile locations, folder navigation, back/forward/up, refresh, live filtering, safe folder creation and Explorer file opening.
- Application catalog sourced from user/shared Start Menu .lnk and .url shortcuts.
- System overview and read-only process monitor.
- Windows Settings hub using an explicit allowlist of official ms-settings pages.
- Three CSS-only themes: Modern, Imperial and Persian Dark. Theme selection is saved locally and does not add background services or processes.

## Performance principles

- Keep one application window and one shared UI runtime for all themes.
- Do not load decorative image packs or theme-specific assets by default.
- Keep periodic work limited to visible features; avoid unnecessary background polling.
- Measure startup, idle memory, CPU and navigation latency on both Windows targets before making comparative performance claims.

## Safety boundary

Cyrus runs without administrator privileges by default. File creation is limited to creating a new child folder in the currently browsed directory. Existing files are not overwritten or deleted. Application launch is limited to discovered Start Menu shortcuts. Process monitoring is read-only. Settings links are allowlisted. No registry writes, shell replacement, process termination, elevation or silent startup changes are performed.

## Build and verification

Run from the windows directory:

```powershell
npm install
npm run build
npm run tauri -- build --bundles nsis
```

The Windows CI workflow builds the x64 application and NSIS installer. A real Windows 10 22H2 and Windows 11 smoke test is required before stable release.

## Later milestones

- Real file operations (copy/move/rename/trash) with conflict handling and undo.
- File previews, tabs, breadcrumb navigation and richer metadata.
- Persisted pinned apps and native application icons.
- Native taskbar/window management and notification integration.
- Optional shell mode only after explicit opt-in, recovery route, accessibility, multi-monitor, sleep/resume, crash recovery and uninstall testing.
- Signed installer, update channel and rollback.
