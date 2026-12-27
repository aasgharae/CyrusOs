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
- Wayland desktop planned; compositor not selected yet
- Wine, with DXVK / VKD3D-Proton where appropriate, planned
- PipeWire audio and NetworkManager networking
- QEMU virtual-machine testing

The current image definition is a package-based mkosi disk image, not a bootc / OSTree system. See [Base System v1.0](docs/architecture/base-system-v1.md).

## Desktop Stack v1.0

The first desktop decisions are recorded in [the Desktop Stack ADR](docs/architecture/desktop-stack-v1.md).

| Component | Selected project | Intended role |
| --- | --- | --- |
| File manager | [Flea](https://github.com/thisisgm/flea) | Cyrus file manager application |
| Taskbar / shell | [Noctalia](https://github.com/noctalia-dev/noctalia) | Panel, taskbar-related functionality, widgets and shell services |
| Start menu / launcher | [Noctalia Launcher](https://github.com/noctalia-dev/noctalia) | Start-style application entry point |

These components are selected but are not yet integrated into the image. Exact revisions, licenses, build requirements and architecture support must be verified before packaging.

## Build the developer image

On a supported Linux host with mkosi, QEMU and OVMF installed:

```bash
make validate
make build
make run
```

See [the build guide](docs/development/building.md) for host requirements and WSL2 notes. The output is written to `mkosi.output/`.

## Repository map

- `boot/` — boot configuration and assets
- `kernel/` — kernel policy and future patches
- `system/` — base OS configuration and services
- `desktop/` — compositor integration and desktop components
- `runtime/` — Wine and compatibility runtime
- `installer/` — installation and recovery tooling
- `packages/` — package definitions
- `tests/` — integration and compatibility tests
- `docs/` — architecture and development documentation

## Development status

**Bootstrap implementation.** The repository now contains a Fedora 45 x86-64 mkosi disk-image definition, build helpers, structural CI and a QEMU UEFI early-boot check. The image has been built and verified through kernel, initramfs and systemd startup to the interactive systemd-firstboot stage. User provisioning is not yet complete; no installer, graphical desktop session or Windows compatibility guarantee is available yet.

See [the architecture decisions](docs/architecture/) for current decisions and integration contracts.
