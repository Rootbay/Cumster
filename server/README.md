# Cumster C2 Server & Operator Workspace

This workspace houses the Command & Control (C2) server and the multi-platform Operator Dashboards. It is designed using a modular, shared-UI architecture to allow consistent user experiences across Desktop, Web, and Mobile interfaces while maintaining a robust, high-performance Axum & QUIC backend.

## Workspace Structure

```text
server/
├── README.md
├── Cargo.toml
└── packages/
    ├── api/      # Standalone C2 Backend (Axum REST/WS & QUIC mTLS Listener)
    ├── ui/       # Shared UI Crate (Dioxus components, routing, views, auth, and state)
    ├── desktop/  # Desktop Operator Application (Dioxus WebView2 target)
    ├── web/      # Web Operator Application (Dioxus Web/WASM target)
    └── mobile/   # Mobile Operator Application (Dioxus Android/iOS target)
```

## Crate Responsibilities

### 1. C2 Backend (`packages/api`)
The core engine of Cumster. It handles all backend services:
* **QUIC Listener:** High-performance, secure mTLS connection hub for client agents on port `4433`.
* **REST & WebSockets:** Axum router that exposes management APIs and frame relays (video, audio, shell, registry) to the operators.
* **Database & Persistence:** Connects to `cumster.db` using SQLite with WAL mode.
* **mTLS Cert Generation:** Automatically provisions CA and keys on startup.

### 2. Operator UI Engine (`packages/ui`)
The visual and behavioral foundation of the Operator Dashboard. Contains:
* **Views:** Modern management interfaces for Remote Desktop, Interactive Shell, File Manager, Audio/Webcam relays, Keylogger, System Info, Clipboard, and Settings.
* **Router & Auth:** High-level navigation (`Route`) and reactive session management (`AuthState`).
* **Design System:** Custom theme tokens, premium layout rules, and responsive glassmorphism styles.

### 3. Platform Targets (`packages/desktop`, `packages/web`, `packages/mobile`)
Minimal entrypoint bundles that compile the shared UI specifically for each client environment:
* **Desktop:** Leverages system-native WebView2 with arguments tailored for hardware-accelerated video codecs (WebCodecs).
* **Web:** Packs the app as highly optimized WASM bundles.
* **Mobile:** Serves as the bootstrap shell for Android and iOS devices.

---

## Getting Started

To launch the C2 C&C suite during development:

### 1. Start the API Server
The API backend must run first to handle cert provisioning and initialize the SQLite database:
```bash
cargo run --bin api
```

### 2. Serve the Operator Interface
Start the operator dashboard for your preferred target platform:

* **Desktop App:**
  ```bash
  dx serve --package desktop
  ```

* **Web App:**
  ```bash
  dx serve --package web
  ```

* **Mobile App:**
  ```bash
  dx serve --package mobile --platform android  # Or ios
  ```
