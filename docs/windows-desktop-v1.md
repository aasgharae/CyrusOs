# Cyrus Desktop — Windows-first launcher

Cyrus Desktop is a user-mode desktop workspace for Windows 11. It is intentionally shipped as a normal application first; it does not replace Explorer, Winlogon, the Windows shell, or system files.

## Included launcher surfaces

- Home dashboard with quick access to the core modules.
- Cyrus Start menu with pinned destinations.
- Bottom taskbar with Start, page shortcuts, search and a local clock.
- Global keyboard-first search (Ctrl+K) across Cyrus pages and discovered Start Menu shortcuts.
- File manager with common profile locations, folder navigation, back/forward/up, refresh, live filtering, safe folder creation, and Explorer file opening.
- Application catalog sourced from user/shared Start Menu .lnk and .url shortcuts, with search and launch.
- System overview for Windows version, host, CPU and memory.
- Read-only process monitor, sorted by CPU.
- Windows Settings hub using an explicit allowlist of official ms-settings pages.

## Safety boundary

Cyrus runs without administrator privileges by default. File creation is limited to creating a new child folder in the currently browsed directory. Existing files are not overwritten or deleted. Application launch is limited to discovered Start Menu shortcuts. Process monitoring is read-only. Settings links are allowlisted. No registry writes, shell replacement, process termination, elevation, or silent startup changes are performed.

## Build and verification

Run from the windows directory:

```powershell
npm install
npm run build
npm run tauri build -- --bundles nsis
```

The Windows CI workflow builds the frontend, checks Rust, explicitly builds the NSIS installer, verifies that both the executable and installer exist, and uploads them as a 14-day artifact. Install/uninstall and interactive smoke tests still need to be performed on a real Windows 11 machine before calling the product release-ready.

## Later milestones

- Real file operations (copy/move/rename/trash) with conflict handling and undo.
- File previews, tabs, breadcrumb navigation and richer metadata.
- Persisted pinned apps and native application icons.
- Native taskbar/window management and notification integration.
- Optional shell mode only after explicit opt-in, recovery route, accessibility, multi-monitor, sleep/resume, crash recovery and uninstall testing.
- Signed installer, update channel and rollback.
