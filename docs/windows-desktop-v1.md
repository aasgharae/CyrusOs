# Cyrus Desktop v1 — Windows implementation plan

## Decision
Pause active Linux distribution feature work and make Cyrus Desktop for Windows 11 x64 the primary product. Keep existing Linux implementation and architecture records; do not delete that work.

## Product boundary
Cyrus is a user-mode desktop environment layered over Windows. It must not replace the Windows kernel, drivers, core services, or recovery environment. The first release is a normal desktop application. Explorer remains available as the recovery shell.

## Technology
- Rust + Tauri 2 native application host and command layer.
- TypeScript + Vite UI, WebView2 rendering.
- Windows APIs and documented Windows URI schemes for OS integration.
- Windows x64 first; ARM64 after separate build and runtime testing.

## First working slice
- Cyrus home dashboard and navigation.
- Read-only directory listing with directory-first sorting.
- Open selected files/folders through Windows Explorer.
- System overview: Windows version, host, CPU and memory.
- No destructive file actions in this slice.

## Shell integration safety
Do not change Winlogon Shell, disable Explorer, replace system files, or silently change startup behavior. Later opt-in shell mode must include a tested Explorer recovery route, per-user consent, login/logout and sleep/resume tests, multi-monitor/accessibility coverage, crash recovery, staged rollout and uninstall verification.

## Security
Run without administrator privileges by default. Keep the Tauri command surface small and typed. Canonicalize filesystem paths, never pass user strings to a shell interpreter, and do not implement recursive deletion, registry writes, process termination or elevation in the first slice.

## Acceptance gates
- Frontend production build succeeds on Windows 11.
- Rust release build succeeds.
- Smoke test opens app, browses profile and opens a folder in Explorer.
- Installer installs/uninstalls without changing active Windows shell.
- Record RAM/CPU idle measurements on target hardware before making performance claims.

## Roadmap
1. Foundation app and CI.
2. File manager: tabs, breadcrumbs, sorting, safe copy/move and preview.
3. App launcher and keyboard-first search.
4. Settings hub and process/resource monitor.
5. Optional desktop panel/taskbar and startup integration.
6. Signed installer, update and rollback.