# Develop Cumster Shared Logic

This skill instructs the agent on how to manage the `shared` Rust crate. This library is the single source of truth for the communication protocol, data models, and cryptography structures shared between the Dioxus Server and the Cumster Client.

## Gotchas
- **No Heavy Dependencies**: The `shared` crate is compiled into both the Dioxus Server (which includes WASM targets) and the stealthy client. **Never** include heavy or platform-specific dependencies like `tokio`, `axum`, `windows-sys`, or UI libraries here. Stick strictly to `serde`, `serde_json`, `thiserror`, and pure cryptographic/math libraries.
- **Strict Serde Derives**: Every struct and enum meant for network communication must derive `Serialize`, `Deserialize`, `Debug`, and `Clone`. 
- **Tagging Enums**: Use `#[serde(tag = "type")]` or similar adjacency tagging on enums to keep JSON payloads clean and easily routable by the client's `PluginManager`.
- **Protocol Breaking Changes**: Modifying a struct here alters the network protocol. If making a breaking change, add a note in your response that older payloads will no longer be able to communicate with the updated server.

## Development Workflow

Follow this procedure when creating shared logic:

- [ ] **Step 1: Identify the Structure**
  Determine if you are defining a new Command (Server -> Client), a Response (Client -> Server), or a core domain model (like system info data).
- [ ] **Step 2: Draft the Code**
  Implement the struct/enum within `shared/src/` using the structure demonstrated in `assets/protocol_template.rs`.
- [ ] **Step 3: Keep it Pure**
  Verify that there is no business logic (like handling network streams or rendering UI) inside the `shared` crate. It should only contain pure functions, types, and trait definitions.

## Output Formatting
When delivering code, clearly specify which file in the `shared/src/` directory is being updated. Output the Rust code block containing the newly derived structs/enums.
