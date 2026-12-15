# Diafragma Desktop

Diafragma Desktop is the native graphical environment for Diafragma OS. It is designed for a clean, keyboard-first workflow inspired by the interaction patterns of well-configured Hyprland desktops, without using Hyprland itself.

## Ownership
- Native compositor/window server built for Diafragma's graphics, input and process APIs.
- First-party panel, workspace switcher, launcher, notifications, quick settings and settings app.
- Native app toolkit and window protocol.
- Foreign-app bridges for Linux and macOS compatibility runtimes.
- One coherent configuration format and visual system.

Do not use Smithay or another Linux compositor framework as the OS desktop foundation. Diafragma needs a compositor that talks to Diafragma kernel graphics/input services. Reusable algorithms and format parsers are fine; the desktop must not depend on Wayland or a Linux session.

## Visual direction
- Floating windows by default with optional tiling layouts.
- Keyboard-first workspaces and application launcher.
- Compact top panel, restrained borders and subtle transitions.
- No forced blur, glow, neon or cyberpunk styling.
- Native apps and compatible foreign apps share the same window management surface.

## Palette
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

The desktop should feel like a polished OS configuration, not a reskinned Linux desktop.

## Design specification

The complete visual and interaction direction is documented in [Quiet Motion](../docs/design/quiet-motion.md). Treat that document as the source of truth for the desktop's visual language and interaction principles.
