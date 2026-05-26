# Cumster Shared UI Engine

The `ui` crate is the front-end core of the Cumster Operator Suite. It houses all of the routing logic, authentication contexts, state hooks, premium layouts, and specific control panels shared across the Desktop, Web, and Mobile bundles.

## Core Features & Crate Layout

```text
ui/src/
├── lib.rs            # Entry point re-exporting views, custom styles, and components
├── routes.rs         # Global Dioxus Router configuration with auth guards and views mapping
├── auth_state.rs     # Reactive JWT authorization context and operator session handlers
├── navbar.rs         # Premium control navigation header containing client alerts and diagnostic feeds
└── views/            # Functional modules mapping operator actions to remote agent relays
    ├── login.rs         # Operator credential gatekeeper
    ├── dashboard.rs     # Overview interface with network performance and agent count charts
    ├── clients/         # Master table displaying active agents, pings, OS icons, and quick actions
    ├── shell/           # Asynchronous terminal window relaying interactive system commands
    ├── taskmanager/     # Process tree inspector with kill/spawn mechanisms
    ├── filemanager/     # Remote file tree navigator supporting upload, download, and file search
    ├── remotedesktop/   # Real-time H.264 video feed renderer (using HTML5 WebCodecs API)
    ├── webcam.rs        # Live camera frame relay panel
    ├── recovery/        # SOTA browser credential recovery inspector
    ├── keylogger.rs     # Key-stroke recorder and system logger panel
    ├── registry/        # Active registry hive explorer
    ├── clipboard/       # Remote clipboard monitor and injector
    └── windowwatcher.rs # Live active window monitor
```

## Premium Design System & Assets

Cumster implements a highly polished, responsive glassmorphism theme using CSS variables located in the shared assets directory:
* **`styling/themes.css`**: Defines dark/light mode background blur, active borders, and gradient schemes.
* **`styling/clients.css`**: Stylizes the main client matrix, status lights, and telemetry indicators.
* **`styling/controls.css`**: Orchestrates custom interactive widgets, charts, and slide-in panels.
* **`styling/forms.css`**: Renders custom login input forms, buttons, and settings sliders.

To ensure consistency, the entrypoint of each target platform calls the shared `PremiumStyles` component:
```rust
rsx! {
    PremiumStyles {}
    Router::<Route> {}
}
```
