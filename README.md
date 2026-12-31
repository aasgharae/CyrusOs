# Cyrus Desktop

Cyrus is pivoting from an independent Linux distribution to a lightweight, installable desktop environment for Windows 11. The existing Linux OS research and implementation are retained in Git history while active product development focuses on Windows.

## Product goal

Provide a coherent alternative desktop experience on top of Windows without replacing the Windows kernel, drivers, services, or recovery mechanisms. Cyrus will progressively provide its own launcher, desktop surface, file manager, settings hub, and system utilities.

## Current implementation

The first Windows prototype lives in `windows/` and uses:
- Rust for the native application and OS integration boundaries.
- Tauri 2 for the desktop application host.
- TypeScript and CSS for the user interface.
- Windows APIs and documented URI schemes for OS integration.

The initial prototype is an ordinary, reversible desktop application. It does **not** replace the Windows shell, alter registry shell keys, disable Explorer, or modify system files. Shell replacement and startup integration are gated on reliable install, recovery, accessibility, and multi-session testing.

## Build on Windows 11

Prerequisites: Windows 11 x64, Rust stable with the MSVC toolchain, Node.js LTS/npm, Microsoft C++ Build Tools, and WebView2 Runtime.

```powershell
cd windows
npm install
npm run tauri dev
```

Release build: `npm run tauri build`.

## Roadmap

1. Foundation: app shell, safe file browsing, app shortcuts and system overview.
2. Daily-use tools: richer file manager, settings hub, search, clipboard history and process viewer.
3. Desktop shell: optional taskbar/launcher and startup integration, with Explorer recovery path.
4. Distribution: signed installer, update channel, diagnostics and rollback.

## Safety

Cyrus runs as a normal user by default. File operations must be explicit and non-destructive; elevated actions require separate consent. Windows remains the underlying OS and its recovery paths must remain available.

## Repository layout

- `windows/` — Windows desktop application
- `docs/windows-desktop-v1.md` — architecture, scope and implementation gates
- `boot/`, `kernel/`, `system/`, `runtime/`, `installer/`, `packages/` — retained Linux OS work and research

The Windows prototype is an early development build, not yet a production shell replacement or signed installer.
