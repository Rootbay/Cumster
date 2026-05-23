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
* **Color Space Transformation:** Standard software encoders expect planar `YUV420p` buffers. Raw buffers are converted by the client from `BGRA` to `YUV420p`.

### 3. Dynamic H.264 Encoding (`MfEncoder`)
The system negotiates and compresses frames in real-time:
* **Hardware Acceleration (Microsoft Media Foundation):** The encoder wrapper (`MfEncoder`) dynamically enumerates systems for H.264 Media Foundation Transforms (MFTs), unlocks asynchronous hardware codecs, sets Constant Bitrate (CBR) controls, and interleaves `YUV420p` data into `NV12` buffers required by system hardware encoders.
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
* **Automatic Lifecycle Termination:** The C2 tracks operator interest in real-time. If the broadcast channel's subscriber count falls to `0` (the operator dashboard is closed), the C2 immediately issues a `StopCapture` action command to the client, triggering clean resource reclamation and loop termination on the host.
