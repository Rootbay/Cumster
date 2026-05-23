# Network Benchmarking Engine

This document describes the high-throughput network benchmarking implementation in Cumster.

---

## Benchmark Flow Diagram

```mermaid
sequenceDiagram
    autonumber
    actor Operator as "Operator (UI)"
    participant C2 as "Axum Server"
    participant Client as "Client Payload"

    Operator->>C2: Trigger Network Benchmark
    C2->>Client: Send Start action command (QUIC)

    rect rgb(20, 83, 45)
        note over Client, C2: Phase 1: Latency & Jitter (configurable echoes)
    end
    loop Latency Iterations
        Client->>C2: Send Ping Echo Frame
        C2-->>Client: Return Pong Echo Frame
    end

    rect rgb(30, 41, 59)
        note over Client, C2: Phase 2: Upload Throughput Check (High-speed stream)
    end
    Client->>C2: Open High-Speed QUIC Stream & Send raw data in 64KB blocks
    C2->>Client: Send UploadFinished packet with speed & duration

    rect rgb(88, 28, 135)
        note over Client, C2: Phase 3: Download Throughput Check (Zero-allocation)
    end
    C2->>Client: Open High-Speed QUIC Stream & Stream dummy data (zero-allocation)
    Client->>Client: Calculate download duration & throughput

    Client->>C2: Submit serialized ResultSummary report
    C2->>Operator: Display stats in Operator Panel & store in task_results
```

---

## Technical Details

### 1. Benchmark Phases & Metrics
The benchmarking engine runs three sequential phases to determine connection health:
* **Phase 1: Latency & Jitter Check:** Transmits a configurable sequence of pings (default `20` echoes) with a 1-second timeout. It calculates:
  * **Minimum, Maximum, and Average RTT** (in milliseconds).
  * **Jitter:** Computed as the average absolute difference between successive round-trip times to evaluate network stability.
* **Phase 2: Upload Throughput Check:** The client opens a dedicated raw stream and transfers a configurable payload (default `10` chunks of `512KB`) using high-speed `64KB` blocks. The server registers the upload data and sends back an `UploadFinished` timing packet.
* **Phase 3: Download Throughput Check:** The server initiates a dedicated QUIC stream and pumps high-speed zero-allocation dummy chunks to the client. The client evaluates the total elapsed time to measure download megabits per second (Mbps).

### 2. Execution Modes
* **Interactive Mode:** Initiated by the operator via the Dioxus UI dashboard settings. The handles dispatching and records the final summary to the SQLite `task_results` table for future reference.
* **Headless Mode:** Run directly on the target host from the client command line:
  ```bash
  cargo run -p client -- --bench-network
  ```
  This mode executes the benchmark autonomously, outputs a live animated progress bar, prints a vibrant, colorized ASCII summary card to `stdout`, and exits.

### 3. QUIC Stream Optimizations
To bypass standard TCP-like congestion throttles during benchmark testing:
* **Congestion Windows:** Per-stream receive windows are optimized to `2MB`, and connection-level receive windows are set to `8MB`.
* **Zero-Allocation Streaming:** Download testing relies on static, zero-allocation memory buffers to maximize raw socket throughput.

---

## Operational Security (OPSEC) Note

> [!WARNING]
> **Operational Security & Network Detection Risk:** 
> Performing high-speed, high-volume throughput benchmarks involves transferring several megabytes of raw streams at maximum interface speeds. Security solutions, Intrusion Detection Systems (IDS), or firewalls may flag this activity as **denial-of-service behavior**, **data exfiltration attempts**, or **suspicious traffic anomalies**. Use caution when initiating benchmarks in sensitive network environments.
