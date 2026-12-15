# Diafragma Desktop

Diafragma will have its own Wayland compositor and desktop shell. It is not Hyprland, a Hyprland fork, or a renamed third-party desktop.

## Architecture

- **Compositor:** first-party Rust compositor built on Smithay's Wayland compositor primitives.
- **Shell:** first-party panel, launcher, workspace UI, notifications, quick settings and session controls.
- **Configuration:** Diafragma-owned TOML configuration with documented, stable defaults.
- **Applications:** normal Linux Wayland/XWayland applications, XDG desktop entries, portals and clipboard/drag-and-drop protocols.
- **Fallback:** XFCE remains available in development images until the Diafragma compositor can start, recover from crashes and support daily use.

Smithay is a compositor framework, not a desktop environment. Using it does not make the resulting compositor Hyprland. Diafragma owns the compositor process, policy, configuration, shell and release lifecycle.

## Visual direction

The goal is a restrained, keyboard-first desktop with the visual clarity people often like in Hyprland setups:

- Dark, low-contrast surfaces with clear focus states.
- Thin borders, modest corner radii and restrained animation.
- A compact top panel with workspaces, focused application, status and clock.
- A centered application launcher and searchable settings.
- Floating windows by default, with predictable tiling/workspace controls.
- No mandatory blur, glow, neon gradients or heavy effects.

### Palette

| Token | Value |
| --- | --- |
| background | `#14131B` |
| surface | `#1D1B27` |
| border | `#393448` |
| text | `#F1EAF5` |
| muted | `#A49AAF` |
| pink | `#E8A9C8` |
| lavender | `#BDA9E8` |
| teal | `#A5D6CE` |
| red | `#E49AAB` |
| yellow | `#E8D5A6` |

## Current status

This is the desktop architecture and design contract, not a claim that a custom compositor already exists. The current ISO retains XFCE as a reliable fallback. The next implementation milestone is a Smithay-based compositor that can open a Wayland session, enumerate outputs and inputs, render a background, launch a terminal and manage basic windows. Only then should it become the default session.
