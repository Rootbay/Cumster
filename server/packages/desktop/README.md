# Cumster Desktop Operator Application

The `desktop` package is the native Windows, macOS, and Linux build target for the operator interface. It is built using the **Dioxus Desktop** backend, embedding a system-native Webview instance (such as WebView2 on Windows) to deliver a zero-latency desktop dashboard app.

## Key Desktop Features & Optimization

* **Hardware-Accelerated Decoding:** To achieve smooth, sub-100ms remote desktop and webcam streams, the desktop app needs the standard HTML5 **WebCodecs API**. Because WebView2 restricts WebCodecs to secure context (`https://` or `localhost`), the entry point sets `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` to force WebView2 to treat the custom Dioxus page protocol (`http://dioxus.index.html`) as a secure origin:
  ```rust
  std::env::set_var(
      "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
      "--unsafely-treat-insecure-origin-as-secure=http://dioxus.index.html",
  );
  ```
* **Shared UI Shell:** Rather than maintaining duplicate UI logic, this crate acts as a thin launcher. It imports the entire routing schema (`ui::routes::Route`) and authentication context (`ui::auth_state::AuthState`) from the shared `ui` crate.
* **Global Custom Styling:** Injects `PremiumStyles` directly into the Dioxus component tree to load custom glassmorphism and modern responsive themes.

## Structure

```text
desktop/
├── Cargo.toml      # Desktop specific Cargo profile with Wry/WebView configurations
└── src/
    └── main.rs     # Platform bootstrapper, initializes WebView2/window properties, runs app loop
```

## How to Run

Compile and run the operator client locally inside Dioxus's hot-reloading shell:

```bash
dx serve --package desktop
```
