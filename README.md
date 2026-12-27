# Cyrus OS

Cyrus OS is an independent desktop operating system project built around the Linux kernel, with a modern desktop experience and a strong focus on practical Windows application compatibility.

## Project principles

- **Usability first:** build a coherent, maintainable operating system rather than disconnected demos.
- **Evidence-based selection:** compare source, licenses, maintenance, dependencies, architecture support, performance and tests before adopting components.
- **Pragmatic implementation:** Rust is preferred for new system components, but mature C, C++ or other implementations remain valid when they are the better engineering choice.
- **Honest compatibility:** Windows applications will use the Wine ecosystem. Applications requiring unsupported kernel drivers, anti-cheat, DRM or proprietary services may not work.
- **Incremental delivery:** validate x86-64 first; bring up ARM64 as a separately tested target.

## Initial platform

- Fedora Linux 45 minimal package base
- Linux kernel from Fedora packages (no custom kernel patches yet)
- UEFI / systemd-boot boot path, assembled by systemd mkosi
- Wayland compositor: Umbriel 1.1.0, pinned and built from source in CI
- Desktop shell / taskbar / launcher: Noctalia (integration pending)
- File manager: Flea (integration pending)
- Wine, with DXVK / VKD3D-Proton where appropriate, planned
- PipeWire audio and NetworkManager networking
- QEMU virtual-machine testing

The current image definition is a package-based mkosi disk image, not a bootc / OSTree system. See [Base System v1.0](docs/architecture/base-system-v1.md).

## Desktop stack

The first desktop decisions are recorded in [the Desktop Stack ADR](docs/architecture/desktop-stack-v1.md). The compositor decision is documented in [the Umbriel ADR](docs/architecture/compositor-umbriel-v1.md).

| Component | Selected project | Intended role |
| --- | --- | --- |
| Compositor | [Umbriel](https://github.com/noctalia-dev/umbriel) | Wayland compositor and window management |
| File manager | [Flea](https://github.com/thisisgm/flea) | Cyrus file manager application |
| Taskbar / shell | [Noctalia](https://github.com/noctalia-dev/noctalia) | Panel, taskbar-related functionality, widgets and shell services |
| Start menu / launcher | [Noctalia Launcher](https://github.com/noctalia-dev/noctalia) | Start-style application entry point |

Umbriel is pinned to an immutable upstream commit. Its build is performed in a Fedora 45 environment and staged into the mkosi image. The full graphical session is not complete: user provisioning, greeter / lock flow, Noctalia integration and runtime tests remain open.

## Build the developer image

On a supported Linux host with mkosi, QEMU, OVMF and Docker installed:

```bash
make validate
make build
make run
```

The image build workflow compiles the pinned Umbriel source in Fedora 45 before assembling the disk image. See [the build guide](docs/development/building.md) for host requirements and WSL2 notes. The output is written to `mkosi.output/`.

## Repository map

- `boot/` — boot configuration and assets
- `kernel/` — kernel policy and future patches
- `system/` — base OS configuration and services
- `desktop/` — compositor integration and desktop components
- `runtime/` — Wine and compatibility runtime
- `installer/` — installation and recovery tooling
- `packages/` — package definitions and upstream pins
- `tests/` — integration and compatibility tests
- `docs/` — architecture and development decisions

## Development status

**Early developer image.** The repository contains a Fedora 45 x86-64 mkosi disk-image definition, build helpers, structural CI and a QEMU UEFI early-boot check. The image can reach the interactive systemd-firstboot stage. User provisioning and a usable graphical desktop session are not yet complete; no installer or Windows compatibility guarantee is available yet.

See [the architecture decisions](docs/architecture/) for current decisions and integration contracts.
