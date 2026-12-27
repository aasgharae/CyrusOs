# Building Cyrus OS

This repository currently builds an early x86-64 developer disk image. It is not an installer or a finished desktop operating system.

## Host requirements

Use a Linux environment with:
- Linux kernel 5.12 or newer and working user namespaces;
- systemd 254 or newer;
- Python 3.9 or newer;
- mkosi 16 or newer (prefer the current upstream release);
- Docker Engine for the isolated Fedora 45 Umbriel source build;
- QEMU and OVMF for virtual-machine testing;
- the image-building dependencies reported by `mkosi dependencies`.

A Windows host should use a full WSL2 Linux distribution with systemd enabled and Docker Desktop / Docker Engine integration. QEMU software emulation can be used if hardware virtualization is unavailable, but will be slower. Native Linux is preferred for the first reproducible build.

mkosi uses host kernel features and namespace operations; running it inside restricted containers or older WSL environments may fail. Docker is used only for the separate compositor compilation step; mkosi itself runs on the Linux host.

## Install on Fedora

Install mkosi and its image dependencies using Fedora packages where available. Then inspect the dependency list:

```bash
sudo dnf install mkosi qemu-system-x86 edk2-ovmf docker
mkosi --version
mkosi dependencies
```

Install any missing dependencies reported by mkosi using the host distribution's package manager. Start Docker before building.

## Install on Ubuntu / WSL2

Install systemd, Python, Docker Engine, QEMU, OVMF, filesystem tools and package-manager support required by mkosi. Prefer the upstream mkosi installation instructions if the distribution package is older than v16.

Before building, verify:
```bash
uname -r
systemctl is-system-running
docker version
mkosi --version
mkosi dependencies
```

If systemd is not running or user namespaces are disabled, fix the host environment first. Do not work around repository signature verification or disable Fedora package signature checks.

## Build and run

From the repository root:

```bash
make validate
make build
make run
```

`make build` first builds the pinned Umbriel source inside a clean Fedora 45 Docker container, stages the installed compositor into `mkosi.extra/`, then assembles the image with mkosi. The immutable upstream version and commit are in `packages/umbriel/source.lock`.

Equivalent direct commands:

```bash
python3 scripts/validate_repo.py
./scripts/build-umbriel-container.sh
mkosi build
mkosi vm
```

The raw disk image and package manifest are written under `mkosi.output/`. The generated Umbriel overlay under `mkosi.extra/usr/` is ignored by Git.

## Current image contents

The initial image uses Fedora 45 x86-64 packages and includes:
- kernel-core, systemd, systemd-udev, systemd-boot and dracut;
- NetworkManager;
- PipeWire and WirePlumber packages for the future desktop session;
- Umbriel 1.1.0, its wlroots runtime and Xwayland support;
- basic command-line diagnostics and SSH client tools.

Umbriel is packaged, but no graphical session or user account provisioning is enabled yet. On first boot, systemd-firstboot requests initial setup (including root password configuration); the CI smoke test verifies UEFI boot through early systemd userspace and intentionally does not claim that first-boot provisioning or multi-user login is complete. Do not expose this development image to an untrusted network.

## Troubleshooting

- **Namespace / mount errors:** check the host kernel, systemd version and unprivileged user namespace policy.
- **Missing QEMU firmware:** install OVMF / edk2 firmware and check that QEMU can locate it.
- **Package not found:** verify Fedora 45 repository availability and package naming before changing the image manifest.
- **Docker build failure:** inspect the Fedora 45 dependency install and Meson output; do not silently substitute a floating Umbriel revision.
- **Out of disk space:** remove stale `mkosi.output/` and cache directories, then rebuild.
- **Slow virtual machine:** use KVM when available; otherwise QEMU TCG is expected to be slower.

## Reproducibility

The Fedora release is pinned, but package repositories continue to receive updates. This is not yet a bit-for-bit reproducible build. The generated JSON package manifest must be retained for each tested artifact. Exact package NEVRAs, upstream component commits and host tool versions will be pinned more tightly before release builds.
