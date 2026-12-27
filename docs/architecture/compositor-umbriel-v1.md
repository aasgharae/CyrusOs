# ADR: Wayland compositor — Umbriel v1

- **Status:** Accepted for the initial x86-64 developer image; runtime session validation remains pending
- **Date:** 2026-12-28
- **Scope:** Wayland compositor and Noctalia shell integration

## Decision

Use [Umbriel](https://github.com/noctalia-dev/umbriel) as the initial Cyrus Wayland compositor, paired with [Noctalia](https://github.com/noctalia-dev/noctalia).

| Field | Selected value |
| --- | --- |
| Upstream version | 1.1.0 |
| Immutable source commit | `1efffc8e6165d3e047e721fadb16546183c4c7c1` |
| License | MIT |
| Implementation | C++23 |
| Compositor foundation | wlroots |
| Renderer / scene graph | `umbrielfx`, an in-tree hard fork of SceneFX |
| Fedora 45 wlroots target | 0.20.1 or newer, strictly below 0.21 |
| Initial architecture | x86-64 |
| Secondary architecture | ARM64; build and runtime validation still required |

The selected source commit is recorded in `packages/umbriel/source.lock`. Production and CI builds must use that immutable commit, not a floating upstream branch.

## Why Umbriel

1. It is a complete compositor, not merely a library or a collection of protocol helpers.
2. It is developed by the Noctalia project and has a first-class pairing and setup path with the selected Cyrus shell.
3. Its feature set covers common desktop window management (scrolling, dwindle, master and stacking layouts, tabs, scratchpads, per-output workspaces and window rules).
4. It includes modern display and gaming paths such as fractional scaling, HDR, VRR, tearing and direct scanout where the hardware and clients support them.
5. The upstream project documents x86-64 and aarch64 Linux package builds. Cyrus will still validate each architecture independently.
6. MIT licensing permits use and redistribution subject to preserving the required notices.

## Important engineering constraint

Umbriel's `umbrielfx` renderer compiles against wlroots private struct layouts. Upstream explicitly requires wlroots **0.20.1 or newer and strictly below 0.21**. Fedora 45 currently provides wlroots 0.20.2, which is within that range.

This is an intentional, monitored coupling—not a promise of compatibility with arbitrary wlroots versions. Cyrus must:
- keep the wlroots ABI in the supported 0.20.x range;
- rebuild Umbriel whenever wlroots or Umbriel changes;
- run the compositor build and session test matrix before updating either pin;
- reject wlroots 0.21 until upstream declares and validates support.

The source-build workflow disables optional tests for the first compile gate. A passing compile is not equivalent to a passing graphical-session test.

## Why not Smithay for this stage

Smithay is a Rust library of compositor building blocks, not a finished compositor. Selecting it would make Cyrus responsible for implementing and maintaining window management, rendering policy, session behavior, protocol integration and the Noctalia compatibility surface. Rust remains preferred for new Cyrus-specific system services, but rewriting a mature compositor stack is not justified when a suitable complete upstream compositor already exists.

Smithay remains a possible future foundation only if Umbriel becomes unsuitable and a separately scoped compositor project is approved.

## Build and image integration

- Source pin: `packages/umbriel/source.lock`
- Build script: `scripts/build-umbriel.sh`
- Build environment: Fedora 45 container, matching the target distribution
- Build system: Meson + Ninja, C++23
- Install prefix: `/usr`
- Session integration: upstream `start-umbriel` launcher and `umbriel.desktop`
- Xwayland is included for X11 application compatibility.

The build workflow stages the upstream install tree into the mkosi image overlay. Cyrus does not vendor or maintain a long-lived Umbriel fork.

## Runtime and security boundaries

Umbriel provides the compositor boundary; it does not by itself complete a desktop session. User provisioning, a trusted greeter / lock-screen flow, Noctalia startup, portal integration and session recovery must be implemented and tested separately. The initial developer image must not be described as a finished graphical desktop.

Screen capture and remote input require a correctly packaged portal backend and explicit permission flow. Do not silently substitute a generic portal backend or claim screen sharing works until tested.

## Validation gates

1. Build the pinned source in a clean Fedora 45 environment.
2. Verify the installed executable, launcher, Wayland session entry and runtime shared-library resolution.
3. Boot the Cyrus image in QEMU and create a non-root user through the planned provisioning flow.
4. Start Umbriel from a local TTY and verify keyboard, pointer, output discovery and logout.
5. Launch Noctalia and verify panel / launcher / taskbar / workspace behavior.
6. Test session lock, idle, clipboard, fractional scaling and multi-monitor hotplug.
7. Test Xwayland applications, including representative Wine applications.
8. Test suspend / resume, compositor crash recovery and clean shutdown.
9. Repeat build and runtime tests on ARM64 before declaring ARM64 support.

Until those gates pass, the compositor is selected and source-buildable, but the Cyrus graphical session is not complete.
