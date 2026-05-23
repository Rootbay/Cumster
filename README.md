# Cumster

<p align="center">
  <img src="docs/assets/logo.png" alt="Cumster Logo" width="200" height="200" />
</p>

Cumster is a modular Remote Administration Tool (RAT) built using Rust to demonstrate systems programming, custom networking protocols, and a plugin-based architecture.

> [!WARNING]
> **Educational & Authorized Testing Disclaimer:** This project is developed exclusively for educational research, system administration, and authorized security audits. Do not deploy this software on any system you do not own or have explicit, written permission to test.

---

## System Architecture & Workflow

The system uses secure, encrypted QUIC transport protocols, an asynchronous event loop, and a modular architecture.

```mermaid
flowchart TB
    %% Styling
    classDef default fill:#0b0f19,stroke:#1e293b,color:#f8fafc,stroke-width:1px;
    classDef highlight fill:#1e1b4b,stroke:#4f46e5,color:#f8fafc,stroke-width:2px;
    classDef db fill:#022c22,stroke:#059669,color:#f8fafc,stroke-width:1.5px;
    
    subgraph Operator ["Operator Terminal (Dioxus UI)"]
        UI["Desktop/Web Interface"]
        WS["WebSockets (Streams)"]
        REST["Axum REST Client"]
    end

    subgraph C2 ["Command & Control Server (Axum & QUIC)"]
        API["Axum REST & WS Router"]
        Relays["WS Frame Relays (Desktop, Webcam, Audio, Chat)"]
        QLis["QUIC Endpoint (Port 4433)"]
        C2Crypt["mTLS Client Verifier (Self-Signed CA)"]
        PRegistry["Plugin Registry"]
    end

    subgraph Persistence ["Database & Security Engine"]
        DB[("cumster.db (SQLite in WAL mode)")]
        CertsGen["Certificate Generator (rcgen)"]
    end

    subgraph Client ["Client Agent (Rust Payload)"]
        QClient["QUIC Endpoint Client"]
        SDispatcher["Skill Dispatcher"]
        subgraph Skills ["Managed Capabilities (Skills)"]
            RD["Remote Desktop (H.264)"]
            SH["Interactive Shell"]
            FM["File Manager"]
            AV["Audio & Webcam Capture"]
            WW["Window Watcher"]
        end
    end

    %% Connections
    UI <--> REST
    UI <--> WS
    
    REST <-->|Axum HTTP endpoints| API
    WS <-->|Low-latency WebSockets| Relays
    
    API <-->|SQL Queries| DB
    QLis <-->|Client tracking & Task queue| DB
    CertsGen -.->|Generates initial CA & keys| QLis
    CertsGen -.->|Signs client credentials| QClient

    Relays <-->|Frame Relay Channel| QLis
    QLis <-->|"Secure QUIC connection (mTLS)"| QClient
    QClient <--> SDispatcher
    SDispatcher <--> RD & SH & FM & AV & WW

    %% Class assignment
    class UI,REST,WS highlight;
    class DB db;
```

### Directory Structure

* **`client/`** - The client payload that runs on target systems.
* **`server/`** - The command-and-control server workspace.
  * **`server/packages/api`** - The Axum-based API server that handles HTTP and WebSocket endpoints.
  * **`server/packages/ui`** - The Dioxus-based desktop dashboard interface for the operator.
* **`shared/`** - Common protocol definitions, models, cryptography, and network routines.
* **`plugins/`** - Extensible feature modules dynamically dispatched by the server and client.
* **`stager/`** - The bootstrap stager binary used to load the main client payload.
* **`docs/`** - Technical articles detailing architectural designs and network flows.
  * [Core System Architecture](file:///c:/Users/hellich/Desktop/Cumster/docs/ARCHITECTURE.md)
  * [Remote Desktop Streaming](file:///c:/Users/hellich/Desktop/Cumster/docs/REMOTE_DESKTOP.md)
  * [Mutual TLS & mTLS Cryptography](file:///c:/Users/hellich/Desktop/Cumster/docs/SECURITY.md)
  * [Network Benchmarking](file:///c:/Users/hellich/Desktop/Cumster/docs/NETWORK_BENCHMARK.md)
* **`obf_macro/`** - Procedural macros used for string and API obfuscation.

---

## Getting Started

### Prerequisites
* **Rust compiler** (v1.75+ recommended)
* **Windows Terminal** (highly recommended for the terminal tabs script)

> [!NOTE]
> **Zero-Configuration Setup:** You do not need to provide database files or TLS certificates manually. On the very first launch, the server automatically creates the SQLite database (`cumster.db`), runs schema migrations, seeds a default operator account (`admin` / `changeme`), and generates all mutual-TLS (mTLS) keys and certificates within a `/certs` directory.

> [!IMPORTANT]
> **The "First-Time Boot" Compilation Gotcha:** Because client credentials are securely embedded at compile-time via `include_bytes!`, attempting to compile the client payload *before* the server's initial launch will result in a compiler "file not found" error. You must **start the server first** to generate the initial certs under `/certs`, and then compile/run the client. If certificates are ever regenerated, the client must be recompiled to match.

### Compatibility & OS Support
* **Server & Operator Dashboard:** Fully cross-platform (supports Windows, macOS, and Linux).
* **Client Payload:** Primarily targeted for **Windows** hosts. Core features like remote desktop streaming (DXGI desktop duplication and GDI capture), interactive shell injection, window watcher hooks, and Media Foundation hardware-accelerated encoding (`MfEncoder`) are Windows-specific.

### Configuration Management
Global configuration variables are managed dynamically:
* **Storage:** Persisted in the SQLite database (`cumster.db`) inside the `settings` table.
* **Control:** Settings (such as the QUIC listener port, default to `4433`, operator interface themes, and payload encryption keys) can be modified directly within the **Settings Panel** of the Operator Dashboard UI.

### Quick Start
For development on Windows, run the `start.bat` file or run `./start.ps1` in PowerShell to automatically compile and launch the API server, operator dashboard, and test client in separate Windows Terminal tabs.

### Compilation Commands

To build and run the individual components manually:

#### 1. Development Mode (Hot-Reloading & Debugging)

* **Start the API Server:**
  ```bash
  cargo run --bin api
  ```
* **Start the Operator Dashboard (via Dioxus CLI):**
  ```bash
  dx serve --package desktop
  ```
* **Run the Client Payload:**
  ```bash
  cargo run -p client
  ```

#### 2. Production Release Mode (Optimized Binaries)

For deployment, compile highly optimized release binaries with stripped debug symbols:

* **Build the API Server:**
  ```bash
  cargo build --release --bin api
  ```
* **Build/Bundle the Operator Dashboard:**
  ```bash
  dx bundle --package desktop --release
  ```
* **Build the Client Payload:**
  ```bash
  cargo build --release -p client
  ```
  *(The output binary will be located at `target/release/client.exe`)*
