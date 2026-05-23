# QUIC Network Benchmark Skill

This skill guides the agent in navigating, modifying, and testing the high-performance **QUIC Network Benchmarking** pipeline in Cumster. It explains the zero-allocation streaming architecture, wire formatting specifications, and execution commands.

---

## Architectural & Design Choices

To accurately profile network connection throughput without causing CPU bottlenecks under gigabit-speed loopback or physical LAN conditions, the benchmark uses a **Zero-Allocation Architecture**:

1. **Latency & Jitter (RTT)**: Operates via 20 small-packet roundtrips at 50ms intervals.
2. **Zero-Allocation Upload Phase**: The client streams raw, un-framed bytes from a single reusable stack buffer over a QUIC unidirectional stream. The server task enters a raw loop to read bytes until EOF, bypassing all Bincode deserialization and heap allocations.
3. **Manual Framed Download Phase**: When responding to a download request, the server manually serializes the small 16-byte protocol header and streams raw bytes from a reusable static buffer directly, bypassing server-side Bincode serialization. The client decodes the raw bytes directly without nested enum deserialization.

---

## The Manual Framing Wire Specification

The client event loop uses standard Bincode to deserialize incoming messages:
```rust
bincode::deserialize::<PluginMessage>(&buf)
```
Where `PluginMessage` is defined as:
```rust
pub struct PluginMessage {
    pub plugin_id: u16,
    pub action_id: u16,
    pub payload: Vec<u8>,
}
```

Bincode serializes `PluginMessage` using the following exact layout:
- `plugin_id`: `u16` (2 bytes, LE)
- `action_id`: `u16` (2 bytes, LE)
- `payload`: `Vec<u8>` (starts with an 8-byte little-endian `u64` representing the length of the vector, followed by the raw bytes)

By manually constructing the **16-byte header**, the server cleanly fulfills Bincode's expectations without performing any dynamic heap allocations or data copying:

| Offset (Bytes) | Size (Bytes) | Type | Description |
| :--- | :--- | :--- | :--- |
| **0..4** | 4 | `u32` LE | **Frame Length**: `(2 + 2 + 8 + to_send) as u32` |
| **4..6** | 2 | `u16` LE | **Plugin ID**: `14` (`PLUGIN_NETWORK_BENCH`) |
| **6..8** | 2 | `u16` LE | **Action ID**: `121` (`ACTION_NET_BENCH_DOWNLOAD_CHUNK`) |
| **8..16** | 8 | `u64` LE | **Bincode Vec Length**: `to_send as u64` |

Following this 16-byte header, the server directly streams `to_send` bytes of raw dummy data.

---

## Key Files & Structure

- **[command.rs](file:///c:/Users/hellich/Desktop/Cumster/shared/src/protocol/command.rs)**: Defines action IDs and plugin ID:
  - `PLUGIN_NETWORK_BENCH = 14`
  - `ACTION_NET_BENCH_START = 120`
  - `ACTION_NET_BENCH_DOWNLOAD_CHUNK = 121`
- **[network_bench.rs](file:///c:/Users/hellich/Desktop/Cumster/shared/src/models/network_bench.rs)**: Defines `NetworkBenchAction` and `NetworkBenchResponse` structures.
- **[c2.rs](file:///c:/Users/hellich/Desktop/Cumster/server/packages/api/src/c2.rs)**: The server core stream handler. Implements raw upload reading loop and manual framed download streaming.
- **[network_bench.rs](file:///c:/Users/hellich/Desktop/Cumster/client/src/plugins/network_bench.rs)**: The client-side plugin engine. Handles active states and performs background throughput loops.
- **[main.rs](file:///c:/Users/hellich/Desktop/Cumster/client/src/main.rs)**: The client application entrypoint. Intercepts `--bench-network` CLI execution.

---

## Diagnostic & Benchmark Commands

### 1. Standalone Headless CLI Benchmark
Runs a high-performance local network benchmark. Requires server running. Keep compiler optimizations active with `--release`:
```powershell
cargo run --release -p client -- --bench-network --ping-count 10 --chunk-count 10 --chunk-size 1048576
```
* **`--ping-count`**: Number of RTT pings (default: 20)
* **`--chunk-count`**: Number of data blocks sent/received (default: 10)
* **`--chunk-size`**: Size of each data block in bytes (default: 524288)

### 2. Triggering Operator Benchmark
To queue or trigger a benchmark asynchronously for an online client, send a `POST` request to the axum REST API endpoint:
```http
POST /api/clients/<HWID>/network-bench
Authorization: Bearer <operator_token>
Content-Type: application/json

{
  "ping_count": 10,
  "chunk_count": 5,
  "chunk_size": 1048576
}
```
The client will execute the diagnostic on the next check-in beacon and report results back to the database.
