# macOS application compatibility

macOS application support is a separate compatibility project. Diafragma remains its own OS and kernel; it will not embed XNU or require a macOS installation.

## Required components
- Mach-O loader, including load commands, segments, relocations and code-signature metadata handling.
- Universal/fat binary inspection and architecture selection.
- Darwin process and syscall ABI translation.
- dyld-compatible dynamic loader behavior.
- Required system libraries and framework-compatible APIs.
- Objective-C runtime and relevant Swift runtime support.
- App bundle structure and Info.plist parsing.
- Application lifecycle, notifications, preferences, launch services and file associations.
- AppKit-compatible windowing and event behavior for GUI applications.
- CoreGraphics/CoreAnimation and a practical graphics API mapping strategy.
- Audio, media, font, input and accessibility services.

## Start with Intel x86-64

The current Diafragma kernel is x86-64. The first macOS compatibility milestone should target Intel x86-64 Mach-O applications. ARM64-only Apple Silicon applications require a separate ARM64 kernel port or a CPU translation system. A binary's architecture is only one part of compatibility; frameworks and system services matter just as much.

## Important limitations

Many macOS applications depend on proprietary Apple frameworks, Apple services, hardware features, DRM, code-signing rules, iCloud, Metal or undocumented behavior. Some components cannot legally or technically be redistributed or recreated as drop-in replacements. Diafragma can implement compatible APIs and its own equivalents where permitted, but cannot promise every macOS app will work.

Do not bundle macOS system frameworks or copyrighted Apple components without a clear legal basis. Prefer clean-room, documented API implementations and open compatibility test cases.
