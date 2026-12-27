# Wayland compositor contract for the Cyrus desktop

Noctalia is a desktop shell, not a compositor or a complete desktop environment. Cyrus must provide a Wayland compositor and surrounding session services that satisfy the shell's runtime requirements.

## Protocol capabilities to validate

Check against the exact Noctalia revision selected for packaging:

- Layer Shell — panels, docks and shell surfaces
- Session Lock — secure lock-screen surface handling
- Idle / idle notification — screen idle and power behavior
- Clipboard — clipboard access and integration
- Foreign Toplevel — taskbar window enumeration and activation
- Workspace protocol / backend — workspace discovery and switching
- Fractional scaling — correct scale handling on mixed-DPI displays

Protocol names and versions must come from the upstream project and compositor implementation. Do not claim compatibility because a protocol name merely appears in a build file.

## Integration tests

For every supported compositor build:
1. Start a clean user session and launch Noctalia automatically.
2. Confirm panel placement, exclusive zones, keyboard focus and input behavior.
3. Open, minimize, activate and close multiple windows; verify taskbar state.
4. Create, rename, switch and remove workspaces; verify shell synchronization.
5. Test lock, unlock and idle transitions.
6. Test clipboard copy / paste across native and Wine applications.
7. Test mixed-DPI monitors, fractional scale, hot-plug and display reconfiguration.
8. Test notification routing and ensure only one notification daemon owns the session.
9. Test tray ownership and avoid duplicate tray hosts.
10. Restart the shell and compositor independently and verify recovery behavior.

## Compositor framework selection

Smithay may be evaluated as a Rust compositor framework, but it is not locked by this decision. Before choosing it or another framework, inspect current protocol support, examples, maintenance, input / output backends, multi-GPU behavior, security boundaries, documentation and ARM64 viability.

## Definition of done

Shell integration is ready for an initial developer image only when required protocols are implemented, integration tests pass on the target compositor, and unsupported features are documented. A successful compile alone is insufficient.
