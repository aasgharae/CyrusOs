# Building Cyrus OS

This repository currently builds an early x86-64 developer disk image. It is not an installer or a finished desktop operating system.

## Host requirements

Use a Linux environment with:
- Linux kernel 5.12 or newer and working user namespaces;
- systemd 254 or newer;
- Python 3.9 or newer;
- mkosi 16 or newer (prefer the current upstream release);
- QEMU and OVMF for virtual-machine testing;
- the image-building dependencies reported by `mkosi dependencies`.

A Windows host should use a full WSL2 Linux distribution with systemd enabled. QEMU software emulation can be used if hardware virtualization is unavailable, but will be slower. Native Linux is preferred for the first reproducible build.

mkosi uses host kernel features and namespace operations; running it inside restricted containers or older WSL environments may fail.

## Install on Fedora

Install mkosi and its image dependencies using Fedora packages where available. Then inspect the dependency list:

```bash
sudo dnf install mkosi qemu-system-x86 edk2-ovmf
mkosi --version
mkosi dependencies
```

Install any missing dependencies reported by mkosi using the host distribution's package manager.

## Install on Ubuntu / WSL2

Install systemd, Python, QEMU, OVMF, filesystem tools and package-manager support required by mkosi. Prefer the upstream mkosi installation instructions if the distribution package is older than v16.

Before building, verify:
```bash
uname -r
systemctl is-system-running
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

Equivalent direct commands:

```bash
python3 scripts/validate_repo.py
mkosi build
mkosi vm
```

The raw disk image and package manifest are written under `mkosi.output/`. Build artifacts are ignored by Git.

## Current image contents

The initial image uses Fedora 45 x86-64 packages and includes:
- kernel-core, systemd, systemd-udev, systemd-boot and dracut;
- NetworkManager;
- PipeWire and WirePlumber packages for the future desktop session;
- basic command-line diagnostics and SSH client tools.

No graphical session or user account provisioning is enabled yet. On first boot, systemd-firstboot requests initial setup (including root password configuration); the CI smoke test verifies UEFI boot through early systemd userspace and intentionally does not claim that first-boot provisioning or multi-user login is complete. Do not expose this development image to an untrusted network.

## Troubleshooting

- **Namespace / mount errors:** check the host kernel, systemd version and unprivileged user namespace policy.
- **Missing QEMU firmware:** install OVMF / edk2 firmware and check that QEMU can locate it.
- **Package not found:** verify Fedora 45 repository availability and package naming before changing the image manifest.
- **Out of disk space:** remove stale `mkosi.output/` and cache directories, then rebuild.
- **Slow virtual machine:** use KVM when available; otherwise QEMU TCG is expected to be slower.

## Reproducibility

The Fedora release is pinned, but package repositories continue to receive updates. This is not yet a bit-for-bit reproducible build. The generated JSON package manifest must be retained for each tested artifact. Exact package NEVRAs, upstream component commits and host tool versions will be pinned more tightly before release builds.
