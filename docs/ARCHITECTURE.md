# System Architecture & Core Design

This document outlines the architectural design, component interactions, and data-flow model of Cumster.

---

## High-Level Component Topology

```mermaid
flowchart TD
    subgraph Operator ["Operator Workspace"]
        UI["Dioxus Desktop UI"]
        WS_Client["WebSocket client"]
        REST_Client["REST API Client"]
    end

    subgraph Server ["Server (Axum)"]
        API["Axum HTTP & WS Endpoints"]
        Relays["In-Memory Relays (DashMap)"]
        Listener["QUIC Server Listener (quinn)"]
        DB[("cumster.db (SQLite + WAL)")]
    end

    subgraph Client ["Client Agent (Rust)"]
        QClient["QUIC Client Endpoint"]
        SDispatcher["Skill Dispatcher"]
        Skills["Capabilities (Registry)"]
    end

    %% Communications
    UI <-->|HTTP REST| API
    UI <-->|Low-Latency WS| Relays
    API <-->|SQL Queries| DB
    Relays <-->|In-Memory Buffer| Listener
    Listener <-->|Secure QUIC + mTLS (Port 4433)| QClient
    QClient <--> SDispatcher
    SDispatcher <--> Skills
```

---

## Core Components

### 1. The Client Payload (Rust)
The client is a lightweight, asynchronous Windows agent structured for stability and modularity:
* **QUIC Client Transport:** Handles connection persistence, keep-alive frames, backoff reconnection logic, and session key caching.
* **Skill Dispatcher:** An internal routing system that matches incoming payloads to specialized capability plugins based on unique plugin IDs.
* **Plugins / Managed Skills:** Standalone modules (e.g., File Manager, Remote Desktop, Shell Execution, Window Watcher) statically dispatched by the main client process.

### 2. The Command & Control (C2) Server (Rust/Axum)
The central manager coordinating active sessions, operator views, and database state:
* **QUIC Listener:** Hosts the core endpoint (port `4433`) accepting authenticated client connections.
* **Axum API Server:** Hosts REST endpoints for operator actions and WebSocket relays for live frame streams (Remote Desktop, Webcam, Audio).
* **SQLite Database:** Operates in Write-Ahead Logging (WAL) mode to persist operator metadata, task queues, results, activity logs, and alert rules without blocking incoming connections.

---

## Communication & Handshake Protocol

All communication between the client and the server flows through the transport layer under the following phases:

1. **Transport mTLS Handshake:** Connections require mutual TLS (mTLS) over QUIC. The Root CA certificate (embedded at compile-time in the client, generated dynamically on first-boot) validates the identity of both endpoints before any application data is sent.
2. **Identification & Registration:** Once the encrypted QUIC tunnel is established, the client transmits a serialized `ClientInfo` registration packet (containing the unique hardware ID (HWID), host info, OS specs, and active window state) over a dedicated uni-stream.
3. **Check-In Event Loop:**
   - **Task Dispatching:** The queries SQLite for pending commands and transmits them over a QUIC uni-stream during check-in.
   - **Asynchronous Execution:** The client routes commands dynamically via the `Skill Dispatcher` to target skills.
   - **Streaming Relays:** High-volume realtime skills (like remote desktop) bypass the database completely, streaming binary-framed H.264 data directly over dedicated QUIC streams to the server's in-memory Relays, which forward them to WS operator clients in real-time.
   - **Standard Responses:** Commands with textual/structured metadata write their output back via QUIC to be stored in the `task_results` database table.

---

## Security Model

* **Transport Layer Encryption:** Enforces TLS 1.3 via `rustls` using modern cipher suites (AES-256-GCM / ChaCha20-Poly1305) wrapped in QUIC.
* **Strict Mutual Authentication (mTLS):** Connections from clients with untrusted certificates are dropped during the initial handshake, preventing unauthorized probing.
* **Compile-Time Embedding:** Root CA certificates, client certificates, and client keys are embedded directly into the compiled client payload binary. The client does not depend on, or read from, external key files on the host's filesystem.
