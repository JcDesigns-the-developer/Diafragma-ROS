# Quiet Motion — Diafragma Desktop Design Language

## Product principle

Diafragma Desktop should feel like a carefully made instrument: responsive, calm, precise and personal. Its visual identity comes from proportion, typography, spacing and interaction quality—not effects layered on top of generic widgets.

The desktop is a first-party Diafragma application environment. It does not depend on Hyprland, Wayland, Smithay, X11 or a Linux desktop session. Hyprland is an interaction reference only.

## Design pillars

1. **Quiet by default.** Use restrained surfaces, readable contrast and a small accent palette. Avoid forced blur, neon, glow, glassmorphism and decorative gradients.
2. **Motion with purpose.** Animations communicate focus, opening, closing, workspace changes and state transitions. Every animation must have a reduced-motion or disabled mode.
3. **Keyboard-first, pointer-complete.** Core operations must be discoverable and usable without a mouse, while pointer interactions remain first-class.
4. **Consistent surfaces.** Native applications, system utilities and compatibility-hosted applications share window controls, focus behavior, workspace rules and accessibility conventions.
5. **Personal without fragmentation.** Themes and layouts are configurable, but the default experience remains coherent and polished.

## Visual tokens

| Token | Value | Purpose |
| --- | --- | --- |
| background | #14131B | Desktop and deep surfaces |
| surface | #1D1B27 | Cards, panels and windows |
| border | #393448 | Dividers and quiet outlines |
| text | #F1EAF5 | Primary text |
| muted | #A49AAF | Secondary text |
| accent | #E8A9C8 | Primary accent and focus |
| accent-secondary | #BDA9E8 | Secondary emphasis |
| success | #A5D6CE | Positive state |
| danger | #E49AAB | Destructive/error state |
| warning | #E8D5A6 | Caution state |

Color must never be the only way to communicate status. Focus indicators must remain visible at all supported contrast settings.

## Desktop composition

### Workspaces
- Provide named and numbered workspaces with fast keyboard switching.
- Support floating windows as the default mode and optional tiling layouts.
- Keep window placement predictable; support centered placement and user-defined rules.
- Show clear focus state without oversized borders or glowing effects.
- Preserve workspace state when a display is reconfigured where practical.

### Panel
- A compact panel provides workspace navigation, active application context, clock and system status.
- Status items are composable and can be hidden or reordered.
- Avoid turning the panel into a dock full of duplicated application controls.

### Launcher
- A single keyboard shortcut opens a focused search surface.
- Search applications, system settings, files and executable actions through explicit providers.
- Results are navigable with arrow keys and Enter; Escape dismisses.
- Search providers must be permission-aware and must not silently execute commands.

### Notifications and quick settings
- Notifications are grouped, dismissible and time-aware.
- Quick settings expose common device and session controls without replacing full settings pages.
- Destructive actions require clear labels and confirmation where appropriate.

### Window behavior
- Windows have consistent titlebar, focus, resize, minimize/maximize and close semantics.
- Tiling is an optional layout policy, not a separate desktop identity.
- Compatibility applications use the same window manager and input conventions as native apps.

## Typography and iconography

- Use a readable UI sans-serif with a monospace face for terminals, diagnostics and code.
- Establish a small type scale with consistent line heights and weights.
- Prefer simple, consistent line icons. Do not mix unrelated icon families.
- Respect text scaling and avoid encoding meaning solely in glyphs.

## Motion specification

- Short transitions for focus and hover.
- Slightly longer transitions for window and workspace changes.
- No perpetual decorative animation.
- Honor a system-wide reduced-motion setting.
- Avoid motion that delays input or makes the desktop feel sluggish.

## Accessibility

- Full keyboard navigation and visible focus.
- Configurable text scaling and high-contrast mode.
- Reduced motion.
- Screen-reader semantics exposed through the native accessibility service.
- Color-independent status communication.
- Input device remapping and configurable shortcuts.

## Implementation boundary

The design language is independent of the compositor implementation. Build reusable native UI primitives and a theme/token service. The compositor owns window placement, focus, stacking, clipping and presentation; the desktop shell owns panel, launcher, notifications and workspace UI; applications use the native toolkit and window protocol.

Do not attempt to build a polished desktop directly into the early kernel framebuffer code. The framebuffer remains a bring-up/debug path until the kernel exposes a stable graphics and input interface to user space.
