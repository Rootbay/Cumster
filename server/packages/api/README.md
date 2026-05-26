# Cumster Command & Control (C2) Daemon

The `api` crate represents the standalone C2 server backend. It acts as the central coordinator in the Cumster ecosystem—accepting encrypted control links from remote Rust agents over custom QUIC streams and serving administrative HTTP/WebSocket APIs to operator dashboards.

## Core Features

* **Dual Network Engines:**
  - **QUIC Listener (Port 4433):** Driven by `s2n-quic` and mutual TLS (mTLS), handling incoming client registration, persistent control channels, and background task queues.
  - **Axum Web Server (Port 8080):** Serves RESTful endpoints for configuration, logging, database queries, and raw WebSocket pipelines for low-latency streaming (e.g., remote desktop H.264 packets).
* **Cryptographic Foundation:** Automatically validates and signs client credentials using a self-signed Root CA generated on first run.
* **Persistent State Machine:** Uses SQLite inside a WAL-mode transaction pool (`cumster.db`) to record connected agents, task states, file manager transfers, keylogger streams, and system settings.
* **Authentication Engine:** Implements bcrypt-hashed credentials and signed JWT tokens for operators connecting via Web/Desktop.

## Codebase Architecture

```text
api/src/
├── main.rs         # Daemon bootstrapper, spins up Axum web router and the QUIC event loop
├── c2.rs           # Core QUIC listener; processes agent frames, heartbeat cycles, and commands
├── db.rs           # SQLite pooling and SQLx migrations driver
├── auth.rs         # Operator authentication, JWT parsing, and session guard middleware
├── plugins.rs      # Dynamic relay handlers mapping UI queries to agent capabilities
└── routes/         # Axum REST & WS route controllers
    ├── clients.rs     # Remote agent metadata & ping registries
    ├── shell.rs       # WS-to-QUIC relay for interactive command shells
    ├── desktop.rs     # High-speed frame relayer for DXGI/GDI screen feeds
    └── ...            # C2 APIs for specific administrative modules
```

## Setup & Running

The API daemon is executed as a standard binary:

```bash
cargo run --bin api
```

On first launch, it will:
1. Initialize the SQLite database `cumster.db` and run migrations.
2. Generate mTLS root and entity certificates in `/certs`.
3. Boot the REST router on port `8080` and the QUIC listener on port `4433`.
