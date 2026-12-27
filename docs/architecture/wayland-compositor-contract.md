# Wayland compositor contract for the Cyrus desktop

## Selected compositor

Cyrus selects [Umbriel](https://github.com/noctalia-dev/umbriel) 1.1.0, pinned to commit `1efffc8e6165d3e047e721fadb16546183c4c7c1`, as the initial Wayland compositor. The decision and its wlroots ABI constraint are recorded in [the Umbriel ADR](compositor-umbriel-v1.md).

Noctalia is a desktop shell, not a compositor or a complete desktop environment. Umbriel and the surrounding session services provide the compositor layer. A selected compositor and a successful build do not, by themselves, prove that the graphical session is usable.

## Protocol and behavior contract

Validate the exact pinned Umbriel and Noctalia revisions together. The following capabilities are required for the intended Cyrus experience:

| Capability | Purpose | Validation status |
| --- | --- | --- |
| Layer shell | Panels, dock, launcher and desktop surfaces | Build/source support; runtime test pending |
| Session lock (`ext-session-lock-v1`) | Secure lock-screen handoff | Upstream documents support; end-to-end test pending |
| Idle notification / inhibition | Display power and idle behavior | Runtime test pending |
| Clipboard and primary selection | Copy/paste across native and Xwayland apps | Runtime test pending |
| Foreign toplevel / taskbar integration | Enumerate, activate and track windows | Noctalia backend integration test pending |
| Workspace discovery and switching | Per-output workspace UI | Noctalia's Umbriel integration test pending |
| Fractional scaling | Mixed-DPI output support | Upstream feature; runtime test pending |
| Xwayland | X11 and Wine application compatibility | Package and runtime test pending |
| Screen capture portal | Screen sharing and capture permission flow | Separate portal packaging and test pending |

Do not mark a capability as passed because a protocol appears in a source file or build manifest. Verify the behavior with a running compositor and the actual shell client.

## Integration test plan

1. Provision a regular user and start a clean local graphical session.
2. Start Umbriel from a TTY; verify keyboard, pointer, input methods and output discovery.
3. Launch Noctalia automatically and verify panel placement, exclusive zones, keyboard focus and input behavior.
4. Open, minimize, activate and close multiple windows; verify taskbar state.
5. Create, rename, switch and remove workspaces; verify shell synchronization per output.
6. Test lock and unlock, including compositor behavior if the greeter stalls or exits.
7. Test clipboard copy/paste between native Wayland and Xwayland applications.
8. Test mixed-DPI monitors, fractional scale, hot-plug and display reconfiguration.
9. Test notification routing and ensure only one notification daemon owns the session.
10. Test tray ownership and avoid duplicate tray hosts.
11. Test Xwayland and representative Wine applications.
12. Test suspend/resume, compositor restart, shell restart, logout and shutdown.
13. Test screen capture only after the dedicated portal backend and permission flow are installed.

## Supply-chain and ABI constraints

Umbriel is MIT-licensed and uses C++23, wlroots and its in-tree `umbrielfx` renderer. Its packaging guide requires wlroots 0.20.1 or newer and strictly below 0.21 because `umbrielfx` uses private wlroots struct layouts. Fedora 45's wlroots 0.20.2 satisfies this requirement.

Keep the Umbriel source commit and wlroots compatibility range explicit. Rebuild and rerun the integration suite for every update. Do not float the compositor to upstream main in a production image.

## Definition of done

The first Cyrus graphical session is ready only when user provisioning, the compositor, Noctalia, lock/greeter, session services and required portal behavior work together in a reproducible image, and the x86-64 integration tests pass. ARM64 remains a separate validation target.
