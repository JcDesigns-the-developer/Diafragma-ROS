# Desktop application compatibility

Diafragma is a Linux desktop, not an application compatibility layer.

## Required compatibility targets

- Native Linux ELF applications using glibc.
- Wayland clients using standard Wayland protocols.
- X11 applications through XWayland.
- XDG desktop entries, MIME handlers and file associations.
- XDG desktop portals for file pickers, screenshots, screen sharing and application sandbox integration.
- PipeWire audio and screen-capture integration.
- Flatpak applications through the standard Flatpak runtime and portal model.
- Steam and other gaming clients where their upstream Linux requirements are met.

## Package sources

- **pacman:** official Arch repositories and the future signed Diafragma repository.
- **Flatpak:** optional sandboxed desktop applications from configured remotes.
- **AUR:** optional community build recipes. AUR packages are not official binaries; users should inspect PKGBUILDs and dependencies before building.
- **AppImage:** supported where the application is compatible with the host libraries and FUSE runtime.

No compatibility promise should be made for every Windows application. Wine/Proton can be offered as optional software, not presented as native Linux application support.
