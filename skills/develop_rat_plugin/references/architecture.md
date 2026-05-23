# Cumster Architecture Reference

The Cumster client is an asynchronous Rust application designed to run stealthily on a target machine. It serves as the agent connecting back to the Command & Control (C2) server.

## Core Components
- **Client Core**: Handles the network transport layer (e.g., WebSockets or raw TCP). It establishes a persistent connection to the C2 and manages cryptographic handshakes (ChaCha20-Poly1305).
- **Plugin Manager**: Acts as a router. It holds a registry of available plugins (`HashMap<&'static str, Box<dyn Plugin>>`). When a command is received, it dispatches the payload to the appropriate plugin.
- **Plugins**: Modular units of execution. They are isolated, meaning a panic in one plugin should ideally be caught and logged rather than bringing down the entire client.

## Communication Protocol
Incoming commands from the server are structured as JSON. 

Example payload:
```json
{
  "plugin": "file_manager",
  "action": "list_directory",
  "args": {
    "path": "C:\\Users\\"
  }
}
```

The Plugin Manager reads the `"plugin"` key, finds `file_manager` in its registry, and passes the `"args"` object to the plugin's `handle_message()` function. 

The plugin processes the request asynchronously and returns a `Result<Option<serde_json::Value>, anyhow::Error>`. If a `Some(Value)` is returned, the Client Core serializes it and transmits it back to the server.
