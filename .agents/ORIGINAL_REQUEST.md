# Original User Request

## Initial Request — 2026-06-01T01:03:48Z

An automated comprehensive audit and feature completion of the Cumster modular Remote Administration Tool (RAT) codebase. The goal is to produce robust, production-ready code with no incomplete stubs.

Working directory: c:\Users\qwertyuiop\source\repos\Cumster-master
Integrity mode: development

## Requirements

### R1. Complete Missing Client Capabilities
Review the `client/src/plugins` directory. Implement all empty placeholders and incomplete features (such as `audio`, `webcam`, `remotedesktop`, `keylogger`, `filemanager`, `shell`, `avnc`, or `recovery`). The code must adhere to the existing `Plugin` trait and asynchronous event loop architecture.

### R2. Complete Server UI Interfaces
For every completed client plugin, ensure the corresponding Dioxus 0.7 desktop UI component in `server/packages/ui/src/views` is fully functional. The UI must send the correct QUIC/WebSocket commands and handle the responses dynamically.

### R3. Maintain Strict Compilation Standards
The entire workspace must compile cleanly on Windows without errors.

## Acceptance Criteria

### Technical Completion
- [ ] `cargo check --workspace` completes successfully with zero compilation errors.
- [ ] No `todo!()` or `unimplemented!()` macros remain in the `client/src/plugins` or `server/packages/ui/src/views` directories.
- [ ] At least 3 new automated test functions have been added to verify plugin dispatch logic.
- [ ] Running `cargo build --release -p client` and `cargo build --release --bin api` succeeds.

## Follow-up — 2026-06-01T01:31:26Z

# Teamwork Project Prompt — Draft

> Status: Launched
> Goal: Craft prompt → get user approval → delegate to teamwork_preview

Stabilize aVNC application capture, enhance window locator resilience, and elevate the UI styling of aVNC and Keylogger to match the premium dark glassmorphic Remote Desktop aesthetic.

Working directory: c:\Users\qwertyuiop\source\repos\Cumster-master
Integrity mode: development

## Requirements

### R1. Stabilize aVNC Window Capture Loop
Analyze and debug the virtual desktop window lookup and capture loop. Standardize the direct window `BitBlt` capture from `GetWindowDC` as the primary capture routine on virtual desktops, reserving `PrintWindow` only as a secondary fallback. This resolves hardware-acceleration / DWM black-screen and 0 FPS streaming failures under background virtual desktops.

### R2. Enhance Window Locator Resilience
Standardize a two-stage fallback window locating strategy inside `find_avnc_window`: for the first 3 seconds (30 attempts), require a strict PID descendant match. If no matching window is found, fall back to capturing any visible application window > 100x100 pixels on that specific virtual desktop. Since the desktop is private, this ensures the launcher window is captured without failing on process tree tracking edge cases.

### R3. Harmonize UI Designs to Premium Glassmorphism
Harmonize the styling of both the `Avnc` Isolated Launcher configuration panel (`server/packages/ui/src/views/avnc.rs`) and the `Keylogger` live view (`server/packages/ui/src/views/keylogger.rs`) to align with the premium glassmorphic, glowing orange/amber dark-mode layout used in the Remote Desktop (`remotedesktop`) view. Replace basic styling with elegant card layouts, curated responsive control forms, and micro-animations.

### R4. Maintain Strict Compilation and Test Standards
Ensure the entire workspace compiles with absolutely zero errors and zero warnings under `cargo check --workspace`. Verify that all automated unit and integration tests continue to pass seamlessly under `cargo test --workspace`.

## Acceptance Criteria

### Technical & Visual Standards
- [ ] The workspace compiles cleanly with `cargo check --workspace` yielding zero errors and zero warnings.
- [ ] Running `cargo test --workspace` executes and passes all 21 automated tests successfully.
- [ ] No `todo!()` or incomplete logic stubs are present.

### Functional aVNC Capture
- [ ] Spawning an isolated browser or app in aVNC successfully launches on the custom virtual desktop, robustly resolves the window handle (via the two-stage lookup), and captures the screen buffer with stable frame rates (no black screens or 0 FPS).

### Aesthetic Excellence
- [ ] Both the `Avnc` config/control layouts and the `Keylogger` views leverage premium styled glassmorphic panels, glowing input/button classes, responsive layouts, and unified orange/amber accent states matching the Remote Desktop toolbar theme.
