# Cumster Web Operator Application

The `web` crate serves as the browser-compatible build target for the operator dashboard, compiling the shared frontend engine into WebAssembly (WASM).

## Architecture & Integration

* **Zero-Footprint WASM Target:** Re-compiles the entire Operator UI suite into highly optimized WASM binaries that execute client-side inside any modern web browser.
* **Shared Routing & Views:** Directly maps the global routing configurations (`ui::routes::Route`), responsive layouts, and background WebSocket relays from the `ui` package.
* **Web Setup (`src/main.rs`):** Launches the browser container, binds the custom favicon asset, sets up the reactive authentication provider, and mounts the shared router.

## Structure

```text
web/
├── Cargo.toml      # Web dependencies and wasm-bindgen configurations
└── src/
    └── main.rs     # Web application bootstrapper
```

## Running the Web Dashboard

To run a hot-reloading development web server:

```bash
dx serve --package web
```

Once running, you can access the Operator Dashboard by opening your browser at the local address printed by the Dioxus CLI (usually `http://localhost:8080`).
