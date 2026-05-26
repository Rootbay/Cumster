# Benchmarks Skill

This skill provides an overview of all the benchmarking tools and tests available in the Cumster codebase. These benchmarks are designed to measure performance, network throughput, and latency across various subsystems.

## Existing Benchmarks

1. **Network Benchmark**
   - **Location:** `client/src/plugins/network_bench.rs` and `docs/NETWORK_BENCHMARK.md`
   - **Description:** A dedicated network benchmarking plugin that measures Round Trip Time (RTT), upload speed, and download speed between the client and server. It supports both standalone headless execution via the CLI and remote triggering via the C2 server.

2. **Remote Desktop Benchmark**
   - **Location:** `client/src/plugins/remotedesktop/bench.rs`
   - **Description:** A headless performance benchmark for the remote desktop feature. It measures frame capture rate, encoding performance (H.264), and overall pipeline latency to ensure a smooth remote viewing experience without exhausting system resources.

3. **Webcam Benchmark**
   - **Location:** `client/src/plugins/webcam/bench.rs`
   - **Description:** Measures the performance of webcam frame capture and compression. It evaluates the time it takes to grab a frame from the device and compress it before sending, ensuring video feeds don't cause significant overhead.

4. **Audio Benchmark**
   - **Location:** `client/src/plugins/audio/bench.rs`
   - **Description:** A headless performance test for the audio capture plugin. It records sample chunks from the microphone, applies any necessary compression, and benchmarks the processing latency to ensure real-time audio streaming remains synchronized.

5. **Keylogger Hook Latency Benchmark**
   - **Location:** `client/src/plugins/keylogger.rs` (Unit test: `benchmark_hook_callback`)
   - **Description:** A synthetic benchmark inside the keylogger module that measures the execution time of the low-level `WH_KEYBOARD_LL` callback (`hook_callback`). This ensures the keystroke interception remains under the operating system's timeout threshold (typically 300ms) to prevent OS-level input lag.

## Running Benchmarks

Many of these benchmarks can be run directly using the client executable by passing the appropriate arguments (e.g., `--bench-rdp`, `--bench-audio`, `--bench-webcam`, `--bench-network`), or by running standard cargo tests for unit-level benchmarks (e.g., `cargo test -- --nocapture benchmark_hook_callback`).
