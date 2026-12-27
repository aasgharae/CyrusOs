# Cyrus OS

Cyrus OS is an independent desktop operating system project built around the Linux kernel, with a modern desktop experience and a strong focus on practical Windows application compatibility.

## Project principles

- **Usability first:** build a coherent, maintainable operating system rather than disconnected demos.
- **Evidence-based selection:** compare source, licenses, maintenance, dependencies, architecture support, performance and tests before adopting components.
- **Pragmatic implementation:** Rust is preferred for new system components, but mature C, C++ or other implementations remain valid when they are the better engineering choice.
- **Honest compatibility:** Windows applications will use the Wine ecosystem. Applications requiring unsupported kernel drivers, anti-cheat, DRM or proprietary services may not work.
- **Incremental delivery:** validate x86-64 first; bring up ARM64 as a separately tested target.

## Initial platform direction

- Linux LTS kernel
- UEFI boot on supported x86-64 hardware
- Wayland-based desktop
- Wine, with DXVK / VKD3D-Proton where appropriate
- PipeWire audio and NetworkManager networking
- QEMU/KVM virtual-machine testing where available

These are architectural directions, not a claim that the system is already bootable or integrated.

## Desktop Stack v1.0

The first desktop decisions are recorded in [the Desktop Stack ADR](docs/architecture/desktop-stack-v1.md).

| Component | Selected project | Intended role |
| --- | --- | --- |
| File manager | [Flea](https://github.com/thisisgm/flea) | Cyrus file manager application |
| Taskbar / shell | [Noctalia](https://github.com/noctalia-dev/noctalia) | Panel, taskbar-related functionality, widgets and shell services |
| Start menu / launcher | [Noctalia Launcher](https://github.com/noctalia-dev/noctalia) | Start-style application entry point |

Selections are integration decisions, not validated binaries. Exact revisions, licenses, build requirements and architecture support must be verified before packaging.

## Planned repository areas

- `boot/` — boot configuration and assets
- `system/` — base OS configuration and services
- `desktop/` — compositor integration and desktop components
- `runtime/` — Wine and compatibility runtime
- `installer/` — installation and recovery tooling
- `packages/` — package definitions
- `tests/` — integration and compatibility tests
- `docs/` — architecture and development documentation

Directories will be added when they contain real project files; this outline does not imply implementation.

## Development status

**Early architecture and repository bootstrap.** No bootable image, installer, desktop session or Windows compatibility guarantee is available yet.

See [docs/architecture](docs/architecture/) for current decisions and integration contracts.
