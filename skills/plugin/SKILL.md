# Cumster Dynamic Plugin System Facts

## Related Paths
- `client/src/plugins/` - The core host environment, plugin manager, and FFI definitions.
- `plugins/` - The directory housing individual plugin modules (e.g., `template-skill`).
- `shared/src/protocol/` - The network protocol definitions (e.g., `ClientResponse`) utilized by the plugins.

## Core Capabilities
- **In-Memory Execution**: Supports loading and executing Position-Independent Code (PIC) and Reflective DLLs (sRDI) directly from memory.
- **Language Agnostic**: Plugins communicate with the core via a strict `extern "C"` `HostInterface`.
- **Asynchronous Decoupling**: Dynamic plugins execute in separate native OS threads and communicate with the C2 agent's Tokio async runtime via thread-safe message queues (`mpsc::Sender`).

## EDR Evasion & OPSEC
- **Module Stomping**: The loader maps a legitimate Windows DLL (e.g., `xpsservices.dll`) using `LoadLibraryA`.
- **Dynamic Section Discovery**: The loader uses `VirtualQuery` to locate the loaded DLL's `.text` (executable) segment.
- **Thread Cloaking**: The loader copies the PIC payload over the legitimate DLL memory using `VirtualProtect` and calls `CreateThread`. 

## Lifecycle & Stability
- **Cooperative Shutdown**: Plugins check an `is_shutdown_requested` callback provided by the host to determine when to exit.
- **Resource Cleanup**: The host cleans up resources by calling `FreeLibrary` on the sacrificial module upon thread exit.
- **Panic Catching**: Native Rust dynamic plugins wrap their execution and message handlers in `std::panic::catch_unwind` to intercept fatal panics across the FFI boundary.
