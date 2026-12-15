# Diafragma Linux kernel

The Linux edition will ship a separately named `linux-diafragma` package. It is a downstream kernel package built from upstream Linux, not a new kernel written from scratch and not the experimental Rust kernel in `/kernel`.

## Engineering contract

- Keep the kernel source traceable to an upstream stable release.
- Maintain Diafragma configuration fragments and patches in this directory.
- Preserve standard Linux syscalls, ELF loading, kernel module support and the Arch userspace ABI.
- Package modules and headers with matching release identifiers.
- Keep a known-good upstream Arch kernel available as a recovery option until the custom package has passed boot, graphics, networking, suspend and upgrade tests.
- Never claim a kernel build is complete until the package builds reproducibly and boots in QEMU and on physical hardware.

## Why this is still Linux application compatible

Applications run against the Linux userspace ABI and standard libraries. The custom kernel does not require applications to be rewritten. Pacman packages, Flatpak applications and manually installed Linux software remain normal Linux software. AUR recipes remain community-maintained build instructions and must be reviewed before use.

## Current status

This directory records the kernel's configuration and packaging requirements. The ISO still boots the stock Arch `linux` kernel. The custom kernel is not yet the default and must not replace the recovery kernel until its package and boot tests exist.
