# Remote Desktop and CLI Benchmark Skill

This skill guides the agent in navigating, modifying, and testing the Remote Desktop capture pipeline and its performance benchmark utility in Cumster.

## Key Files & Structure

The Remote Desktop and capture system consists of the following critical files:

- **[dxgi_capture.rs](file:///c:/Users/hellich/Desktop/Cumster/client/src/plugins/dxgi_capture.rs)**: The GPU-accelerated DXGI Desktop Duplication capture path. It initializes a D3D11 device/context and uses a D3D11 Video Processor to offload color conversion (BGRA to NV12) and downscaling to the hardware GPU (averaging ~4ms capture latency and 0ms CPU YUV conversion!).
- **[capture.rs](file:///c:/Users/hellich/Desktop/Cumster/client/src/plugins/remotedesktop/capture.rs)**: The production capture module that coordinates the frame acquisition loops, active cursor rendering, and GDI zero-copy fallback when DXGI is unavailable.
- **[bench.rs](file:///c:/Users/hellich/Desktop/Cumster/client/src/plugins/remotedesktop/bench.rs)**: The standalone headless CLI performance benchmark tool that operates completely free of GUI or network dependencies to profile capture/encoding latency.
- **[yuv.rs](file:///c:/Users/hellich/Desktop/Cumster/client/src/plugins/remotedesktop/yuv.rs)**: The CPU-based planar YUV420p color converter used as a fallback. It leverages Rayon parallel iterators to convert BGRA directly to planar YUV in a single pass.
- **[mod.rs](file:///c:/Users/hellich/Desktop/Cumster/client/src/plugins/remotedesktop/mod.rs)**: Entrypoint for the `remotedesktop` plugin module.
- **[main.rs](file:///c:/Users/hellich/Desktop/Cumster/client/src/main.rs)**: The application entrypoint which parses CLI flags to intercept `--bench` execution.

---

## Benchmark Commands

To test latency, FPS, and compression ratios under realistic workloads, run the performance benchmark in **Release Mode** (`--release`) to ensure compiler optimizations are fully active:

### 1. Default Benchmark (5 Seconds)
Runs a 5-second trial on the default primary monitor, testing DXGI GPU capture first and falling back to GDI if unavailable:
```powershell
cargo run --release -p client -- --bench --duration 5
```

### 2. Profile a Specific Monitor
Specifies which monitor index to capture from (starts at `0` for primary):
```powershell
cargo run --release -p client -- --bench --duration 5 --monitor 1
```

### 3. Test Downscaled Capture Resolution
Specifies a custom target width and height to benchmark downscaling performance (the GPU Video Processor or GDI nearest-neighbor scale engine will downscale the captured frame to this resolution before H.264 encoding):
```powershell
cargo run --release -p client -- --bench --width 1280 --height 720
```
