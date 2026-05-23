# Security & Mutual TLS (mTLS) Cryptography

This document describes the mutual TLS (mTLS) cryptographic implementation, session management, and credential security model in Cumster.

---

## Mutual TLS Handshake Overview

```mermaid
sequenceDiagram
    autonumber
    participant Client as "Client Agent"
    participant C2 as "Server (Listener)"

    rect rgb(30, 27, 75)
        note over Client, C2: Both endpoints have the local CA cert pre-trusted
    end

    Client->>C2: Initiate QUIC Connection + Client Hello
    C2-->>Client: Server Hello + server_cert.der (signed by CA)
    Client->>Client: Verify Server Certificate against Local CA
    Client-->>C2: client_cert.der (signed by CA) + Client Key Exchange
    C2->>C2: Verify Client Certificate against Local CA
    C2-->>Client: Handshake Finished (Encrypted Channel Established)
```

---

## Technical Details

### 1. Mutual TLS (mTLS) over QUIC
The system enforces mutual TLS (mTLS) over QUIC at the transport layer:
* **Server Verification:** The client validates that the server's certificate is signed by the trusted Root CA.
* **Client Verification:** The server validates that the client's certificate is signed by the trusted Root CA. Connections without a valid certificate signed by the CA are rejected during the TLS handshake.
* **Encryption Ciphers:** Quinn delegates connection security to `rustls` v0.23+ using high-security modern ciphers (TLS 1.3, prioritizing AES-256-GCM and ChaCha20-Poly1305).

### 2. Compile-Time Certificate Embedding
Cryptographic credentials are embedded directly inside the client binary at compile-time:
```rust
// In client/src/main.rs:
let ca_cert = include_bytes!("../../certs/ca_cert.der");
let client_cert = include_bytes!("../../certs/client_cert.der");
let client_key = include_bytes!("../../certs/client_key.der");
```
* **Runtime Behavior:** The client operates as a self-contained binary and does not read external certificate or key files from the host's filesystem at runtime.

### 3. PKI Generation
On the first run of the server, the server uses the `rcgen` crate to generate a Private Key Infrastructure (PKI) under `/certs`:
1. **Root CA:** Generates a self-signed Root CA (`ca_cert.der`).
2. **Server Certificate:** Generates a server certificate (`server_cert.der` / `server_key.der`) signed by the Root CA, valid for `localhost` and `127.0.0.1`.
3. **Client Certificate:** Generates a client certificate (`client_cert.der` / `client_key.der`) signed by the Root CA.

### 4. Operator Authentication & Session Security
* **Argon2 Password Hashing:** Operator passwords are secure at rest. Default credentials (`admin`/`changeme`) and any custom accounts created are hashed dynamically using the **Argon2** password hashing algorithm (generating dynamic salts via a secure random `OsRng` source).
* **Token Session Management:** Upon successful login, the server generates a cryptographically unique `UUIDv4` session token.
* **Double-Tier Caching:** Tokens are stored in the SQLite database to survive server restarts and cached in-memory in the C2's `operator_sessions` map (using a concurrent `DashMap`) to achieve zero-latency lookup times for Axum REST and WebSocket routes.

---

## Threat Model & Security Recommendations

### 1. Client Binary Reverse Engineering (OPSEC Risk)
> [!IMPORTANT]
> **Static Certificate Risk:** Because client keys are embedded directly inside the client payload, a reverse-engineer who acquires the binary can extract the client-side private key and authenticate directly to the server. 
> * **Mitigation:** Protect compiled payloads using binary obfuscators (like Packer or LLVM-obfuscators). For operational testing, generate a distinct Root CA and client certificate set for separate client clusters to isolate the blast radius of a compromised payload.

### 2. Certificate Blacklisting & Revocation
* **Current Behavior:** The C2 endpoint checks client certificates solely against the local CA authority.
* **Mitigation:** Since standard CRLs (Certificate Revocation Lists) aren't checked dynamically on QUIC stream initiation, developers can black-list compromised client HWIDs directly within the database or replace CA credentials entirely when a payload is leaked.

### 3. Data at Rest Security
* **SQLite Database:** The SQLite database file (`cumster.db`) stores system info, activity logs, and rule metrics in plain text.
* **Mitigation:** For production setups, host the database on encrypted filesystems or replace standard `sqlx::Sqlite` drivers with `SQLCipher` to encrypt databases at rest.
