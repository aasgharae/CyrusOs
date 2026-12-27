# ADR: Desktop Stack v1.0

- **Status:** Accepted for initial integration
- **Date:** 2026-12-27
- **Scope:** File manager, taskbar / desktop shell, Start-style launcher

## Decisions

### File manager — Flea

Upstream: https://github.com/thisisgm/flea

Flea is selected as the initial file-manager candidate: a native Rust/GPUI application with a broad desktop file-management feature set. Upstream performance comparisons are developer-reported and are not independent benchmarks.

Integration:
- Prefer a pinned upstream release or commit as a separately packaged application.
- Do not vendor or rewrite it by default.
- Verify the license and dependency licenses at the exact pinned revision.
- Verify x86-64 and ARM64 builds, GPUI platform requirements, accessibility, file-operation safety and behavior on Cyrus.
- Run reproducible benchmarks before making performance claims.

### Taskbar / shell — Noctalia

Upstream: https://github.com/noctalia-dev/noctalia

Noctalia is selected as the initial desktop-shell candidate. Its scope includes panels / bars, taskbar-related functionality, widgets, workspaces, tray, notifications, launcher, control center, wallpaper and other shell services.

Integration:
- Treat Noctalia as the shell layer, not as the compositor or complete desktop environment.
- Package a pinned revision and maintain Cyrus configuration separately.
- Avoid a long-lived fork unless configuration or upstream integration is insufficient.
- Audit implementation language, license, dependencies, build system and compositor integrations at the exact revision before pinning.

### Start menu — Noctalia Launcher

The Noctalia launcher is selected for a consistent Start-style entry point alongside the shell. Cyrus may provide branded layout, search configuration and application categories without unnecessarily forking upstream.

## Required compositor contract

Noctalia requires compositor-provided Wayland functionality. Validate the protocols and behavior in [the compositor contract](wayland-compositor-contract.md), including layer-shell, session lock, idle handling, clipboard, foreign toplevels, workspaces and fractional scaling.

A protocol being advertised is not sufficient; behavior must be tested with Noctalia on the target compositor.

## License and supply-chain gate

A public repository is not automatically cleared for distribution. Before packaging each pinned revision:
1. Read the upstream license file at that exact commit.
2. Inventory runtime / build dependencies and their licenses.
3. Record upstream URL, tag / commit SHA, license identifier, build instructions and patches.
4. Check redistribution, modification and commercial distribution terms.
5. Preserve required copyright and license notices.

Do not assume the same license applies to every dependency or asset.

## Architecture targets

- x86-64 is the first implementation and release target.
- ARM64 is a required design target, but support is incomplete until each selected component builds and runs there.
- Keep architecture-specific packaging and runtime checks explicit.

## Performance and quality gates

Upstream benchmark figures are not Cyrus results. Establish a reproducible baseline for cold / warm startup, idle / active memory (RSS / PSS), CPU use, large-directory rendering and scrolling, search latency, multi-monitor behavior, fractional scaling and memory pressure.

Run at least five measured repetitions after warm-up, record hardware / software versions, and report median plus spread. Compare equivalent workloads.

## Revisit conditions

Reopen this decision if a project becomes unmaintained, license terms block distribution, ARM64 support is unavailable, compositor gaps prevent a stable shell, measured performance / reliability is materially worse than alternatives, or security / maintenance costs become unacceptable.
