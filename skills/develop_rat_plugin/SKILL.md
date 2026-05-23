# Develop Cumster Plugin

This skill guides the agent in creating a new Rust plugin (a capability module) for the Cumster Remote Administration Tool (RAT). It establishes the rules, formatting, and workflow necessary to integrate seamlessly with the Cumster core.

## Gotchas

- **Async Environment**: Cumster relies entirely on the `tokio` runtime. **Never** use blocking operations like `std::fs::read` or `std::process::Command` as they will stall the async reactor. Always use their `tokio::fs` and `tokio::process` counterparts.
- **Serialization Requirements**: Communication between the C2 and the client is heavily JSON-based. All input arguments and returned results must be valid `serde_json::Value` objects.
- **Trait Objects & Concurrency**: Plugins are registered and stored as trait objects (`Box<dyn Plugin>`). Your plugin struct must implement `Send + Sync`. If you need to share state within your plugin, use `std::sync::Arc` paired with `tokio::sync::Mutex` or `tokio::sync::RwLock`.

## Development Workflow

Follow this procedure strictly when generating a new plugin:

- [ ] **Step 1: Scope the Capability** 
  Determine exactly what action the plugin performs (e.g., keylogging, file system listing, process injection). Keep the scope focused.
- [ ] **Step 2: Check the Architecture**
  If you are unfamiliar with how the Cumster client connects to the C2 or routes incoming messages, read `references/architecture.md`.
- [ ] **Step 3: Draft the Code**
  Use the template located in `assets/plugin_template.rs`.
  - Rename `TemplatePlugin` to a descriptive name (e.g., `ProcessManagerPlugin`).
  - Implement the `name()` and `handle_message()` trait methods.
- [ ] **Step 4: Register the Plugin**
  Provide instructions to the user on how to add the plugin to the `PluginManager` registration loop in `main.rs`.
- [ ] **Step 5: Validation Check**
  Verify your implementation against common pitfalls: Are you leaking sensitive error details? Are you using `tokio` for I/O? Have you sanitized inputs (like file paths) coming from the C2?

## Output Formatting
When delivering the code to the user, present the finalized plugin as a single code block representing the `.rs` file (e.g., `src/plugins/process_manager.rs`), followed by a small snippet showing the `main.rs` registration.
