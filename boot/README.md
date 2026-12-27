# Boot subsystem

Reserved for UEFI boot configuration, systemd-boot integration, initramfs policy and future recovery / installer boot assets.

The first image currently delegates EFI partition and boot artifact assembly to mkosi and systemd-repart. Do not add a second bootloader path until the first QEMU boot is validated.
