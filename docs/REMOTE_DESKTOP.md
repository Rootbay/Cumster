# Remote Desktop Streaming & H.264 Encoding

This document describes the Remote Desktop streaming and dynamic H.264 encoding implementation in Cumster.

---

## Data Flow

```mermaid
sequenceDiagram
    autonumber
    actor Operator as "Operator (UI)"
    participant C2 as "Axum Server"
    participant Client as "Client Payload"
    participant Capture as "DXGI / GDI Capture"
    participant MfEnc as "MfEncoder (Media Foundation / OpenH264)"

    Operator->>C2: Start Desktop Stream (REST / WebSocket)
    C2->>Client: Send StartCapture command over QUIC stream
    Client->>Client: Activate Streaming Flags & Spawn Loop Thread

    loop Streaming Event Loop
        Client->>Capture: Acquire Screen Buffer (DXGI / GDI Fallback)
        Capture-->>Client: Raw BGRA Buffer
        Client->>Client: Scale (Rayon Nearest-Neighbor) & Convert to YUV420p
        Client->>MfEnc: Encode YUV into H.264 Packets (NV12 Interleaving)
        MfEnc-->>Client: Compressed NAL Payload
        Client->>C2: Write custom framed packet to persistent QUIC Uni-Stream
        C2->>Operator: Relay packet over WebSocket broadcast
        Operator->>Operator: Decode and render to Canvas
    end

    Note over Operator, Client: Auto-Termination: WebSocket closes (Subscribers = 0)
    C2->>Client: Send StopCapture command over QUIC
    Client->>Client: Deactivate Streaming Flags, terminate thread & release GDI/DIB handles
```

---

## Technical Details

### 1. Capture Backends
The system supports two dynamic capture backends managed on a dedicated background execution thread:
* **GPU-Accelerated DXGI Capture:** The client attempts to capture desktop frames using the high-performance Windows DXGI Desktop Duplication API.
* **GDI & aVNC Fallback:** If DXGI is unavailable or encounters consecutive failures (5+), it falls back seamlessly to GDI capture. In application isolation (`aVNC`) mode, GDI capture is used directly via `PrintWindow` or `BitBlt` with custom off-screen window alignment and client-side virtual cursor overlay rendering.

### 2. Processing & Color Space Conversion
* **Scaling:** Captured `BGRA` frames are dynamically resized to the target operator aspect ratio using multi-threaded, parallelized nearest-neighbor scaling (powered by the `rayon` crate).
* **Color Space Transformation & Contiguous NV12 Bypass:** 
  * Standard software encoders expect planar `YUV420p` buffers. Raw `BGRA` buffers are converted by the client to `YUV420p` as needed.
  * **Zero-Copy GPU Bypass:** If using DXGI capture with a Media Foundation H.264 MFT (which natively prefers `NV12`), the GPU captures raw `NV12` frames directly from the desktop. The client bypasses the `YUV420p` conversion phase entirely, feeding contiguous `NV12` data directly into the encoder. This achieves **0.00ms YUV conversion overhead** and drastically reduces CPU usage.

### 3. Dynamic H.264 Encoding (`MfEncoder`)
The system negotiates and compresses frames in real-time:
* **Hardware Acceleration (Microsoft Media Foundation):** The encoder wrapper (`MfEncoder`) dynamically enumerates systems for H.264 Media Foundation Transforms (MFTs), unlocks asynchronous hardware codecs, and sets Constant Bitrate (CBR) controls.
* **Macroblock & Stride Alignment:** To avoid the system-level `MF_E_BUFFERTOOSMALL` (`0xC00D36B1`) and configuration errors common to synchronous video MFTs:
  * Frame sizes are negotiated on macroblock-aligned bounds ($16 \times 16$ pixel grids, e.g., $1920 \times 1088$ instead of $1920 \times 1080$).
  * The memory pitch is explicitly set on the media type using the `MF_MT_DEFAULT_STRIDE` attribute.
  * Hardware/Software boundary crossing is done using standard contiguous 1D memory buffers (`MFCreateMemoryBuffer`) and dynamic output sample sizing queried via `GetOutputStreamInfo` rather than hardcoded allocations.
* **CPU Fallback (OpenH264):** If Media Foundation H.264 MFTs are missing, the encoder seamlessly falls back to a multi-threaded software OpenH264 wrapper using timestamp-based rate control.
* **Dynamic Bitrate:** The target bitrate is calculated adaptively based on the quality parameter (`0-51` slider) and dynamically updated on the encoder without restarting the stream.

### 4. Custom Wire Framing Layout
Packets sent from the client over QUIC are framed using a custom byte structure to minimize envelope overhead:
* **Client to Server Header Structure:**
  ```
  [1-byte marker (0x01)]
  [1-byte keyframe flag (0/1)]
  [8-byte timestamp LE (u64)]
  [8-byte sequence index LE (u64)]
  [2-byte width LE (u16)]
  [2-byte height LE (u16)]
  [H.264 Compressed NAL Payload]
  ```
* **C2 to Operator WS Structure:** Pushed over `/api/clients/:hwid/remote-desktop/ws`:
  ```
  [1-byte keyframe flag]
  [8-byte timestamp LE (u64)]
  [H.264 Compressed NAL Payload]
  ```

### 5. Persistent QUIC Uni-Streams & WebSocket Broadcast
* **Zero-Reconnection Streams:** Multiple frames are continuously written to a single long-running QUIC uni-stream to avoid connection overhead. If the stream closes unexpectedly, the client automatically recovers by opening a new one.
* **WebSocket Relaying:** The Axum API server routes low-latency packets in-memory directly to WebSocket subscribers without hitting persistent SQLite storage.
* **Automatic Disconnection Cleanup Guard:**
  * **C2 Active Tracking:** The C2 tracks operator interest in real-time. If the broadcast channel's subscriber count falls to `0` (the operator dashboard is closed), the C2 immediately issues a `StopCapture` action command to the client.
  * **Client-Side RAII Protection:** To handle abrupt tab closures, network dropouts, or reconnects where a command cannot be successfully received, the client implements a connection-scoped RAII **`StreamingCleanupGuard`** in [dispatcher.rs](file:///C:/Users/hellich/Desktop/Cumster/client/src/dispatcher.rs). The moment the QUIC connection drops or exits, Rust automatically drops the guard, triggering synchronous termination commands for active Remote Desktop capture, Audio recording, and Webcam loops, completely preventing background resource/thread leaks.
