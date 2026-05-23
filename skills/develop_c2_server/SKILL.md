# Develop Cumster Server (Dioxus)

This skill instructs the agent on how to build and expand the Command & Control (C2) server and operator dashboard using the Dioxus Fullstack framework (Axum Backend + Dioxus WASM Frontend).

## Gotchas

- **Server vs. Client Context**: Dioxus `#[component]` functions compile to WebAssembly and run in the browser. Database connections, raw TCP listeners (for payloads), and file system access **must** be placed in Axum routes or `#[server]` functions. 
- **WASM Compatibility**: Rust crates that rely on system threads, blocking I/O, or raw sockets (like `tokio::net` or `sqlx`) will fail to compile if included in the WASM build. Always gate backend-only code behind `#[cfg(feature = "server")]`.
- **State Management**: 
  - *Frontend State*: Use Dioxus hooks (`use_signal`, `use_resource`, `use_coroutine`).
  - *Backend State*: Use Axum's `State` extractor (e.g., `Arc<RwLock<ServerState>>`) to track active connections from the payloads.

## Development Workflow

Follow this procedure when creating new features:

- [ ] **Step 1: Isolate the Scope**
  Determine if the new feature is a UI enhancement (Frontend) or a core server capability (Backend routing/listeners).
- [ ] **Step 2: Read References**
  If unsure how the UI communicates with the backend or how RATs connect, read `references/architecture.md`.
- [ ] **Step 3: Implement Backend Logic**
  If you need the UI to trigger a backend action (like sending a command to a RAT), create a Server Function using `assets/server_function_template.rs`. Ensure it is correctly gated.
- [ ] **Step 4: Implement Frontend UI**
  If building the operator dashboard, use `assets/dioxus_component_template.rs`. Use the `rsx!` macro effectively, and manage asynchronous backend calls using `spawn(async move { ... })` or `use_resource`.
- [ ] **Step 5: Review Compilation Boundaries**
  Double-check that no backend-specific code leaked outside of `#[cfg(feature = "server")]` or `#[server]` blocks.

## Output Formatting
When delivering code, clearly specify whether you are providing a Frontend component, a Backend handler, or a Server Function. Output the code block and explicitly note which file (e.g., `src/ui/bot_list.rs` or `src/server/rpc.rs`) it belongs to.
