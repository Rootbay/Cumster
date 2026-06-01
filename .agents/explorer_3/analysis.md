# UI Styling Analysis and Glassmorphic Theme Design Strategy

This report analyzes the UI layout of key views in the Cumster client dashboard to design a unified premium dark glassmorphic look-and-feel. Using the `Remote Desktop` view as the styling baseline, we provide a complete, high-fidelity strategy to stylize the `Isolated App Launcher (AVNC)` and `Live Keylogger` views to achieve design parity with glowing amber/orange accents and fluid micro-animations.

---

## 1. Executive Summary & Design System Analysis

The Cumster user interface utilizes a dark, premium cyber-ops aesthetic characterized by deep space backdrops, glassmorphic panels, and glowing amber/orange accent highlights.

### Design Baseline Properties (from `Remote Desktop` & `themes.css`)
*   **Canvas/Backdrop**: Deep obsidian black-blue (`#0a0a0f` / `var(--canvas)`).
*   **Aesthetic Theme**: Premium glassmorphic with high blur values.
*   **Glass Containers**: `.glass-panel` / `bg-[var(--surface-glass)]` (`rgba(20, 20, 25, 0.75)` with a backdrop blur of `16px` and subtle translucent white borders `border-[var(--border-subtle)]` (`rgba(255, 255, 255, 0.08)`).
*   **Accent Color**: Orange/Amber (`#FF7B24` / `var(--accent)`).
*   **Accent Glows**: `var(--glow-accent)` (`rgba(255, 123, 36, 0.6)`) and `var(--accent-dim)` (`rgba(255, 123, 36, 0.15)`).
*   **Status Indicators**: Glowing green (`#00D084` / `var(--status-online)`) and muted gray (`#6B6B78` / `var(--status-offline)`).
*   **Interactive Hover States**: `var(--surface-hover)` (`rgba(40, 40, 45, 1)`) with scale-up translation and subtle orange shadow transitions.

---

## 2. Remote Desktop Styling Baseline Investigation

An investigation of `server/packages/ui/src/views/remotedesktop` reveals how these styles are successfully applied:

### Observation 2.1: Canvas Layout & Structure
*   **File Path**: `server/packages/ui/src/views/remotedesktop/mod.rs` (Lines 176–241)
*   **Structural Layout**:
    ```rust
    div {
        id: "remote-desktop-container",
        class: "h-full flex flex-col",
        style: "background: #0a0a0f;", // Deep theme background
        
        Toolbar { ... }
        RemoteDesktopCanvas { ... }
        // Status Bar
        div {
            class: "flex items-center justify-between px-3 py-1.5 bg-[var(--surface-glass)] border-t border-[var(--border-subtle)]",
            ...
        }
    }
    ```

### Observation 2.2: Toolbar Design & Dropdown Controls
*   **File Path**: `server/packages/ui/src/views/remotedesktop/toolbar.rs` (Lines 213–353)
*   **Key Design Tokens**:
    *   **Toolbar wrapper**: `bg-[var(--surface-glass)] border-b border-[var(--border-subtle)] backdrop-blur-md`
    *   **Controls wrapper**: `flex items-center gap-2`
    *   **Dropdown Button Class**: Custom dropdown buttons utilize:
        `"flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]"`
    *   **Interactive Toggles (Mouse/Keyboard)**: Animated using custom conditional Dioxus classes to smoothly fade colors and shift backdrops:
        ```rust
        class: if mouse_input_enabled() {
            "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--accent)] bg-[var(--surface-hover)]"
        } else {
            "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)]"
        }
        ```

---

## 3. Isolated App Launcher (AVNC) Styling Strategy

### Current Assessment
The AVNC configuration panel in `server/packages/ui/src/views/avnc.rs` already contains custom CSS and a glassmorphic offline card layout (Lines 346–492). However, when the session goes **online**, the top toolbar and quality controls regress to raw browser elements.

### Styling Strategy Proposals for `avnc.rs`

1.  **Refine top Connected Toolbar & Stop Button**:
    *   Currently (Lines 285–340), the active session toolbar uses a generic range slider and a basic red stop button.
    *   *Upgrade Strategy*:
        *   Replace the raw `<input type="range">` with a highly styled premium glassmorphic slider utilizing a custom range track and an amber thumb with a glowing shadow.
        *   Change the range slider label to a micro-caps capsule matching Remote Desktop status badges.
        *   Style the Stop button as a glowing red glass square button.

2.  **Harmonize Bottom Floating Toolbar**:
    *   Currently (Lines 517–566), the bottom floating toolbar uses standard border colors and static states.
    *   *Upgrade Strategy*:
        *   Enhance with a continuous pulse glow matching `var(--glow-accent)`.
        *   Apply smooth hover transitions to the "Inputs Enabled/Blocked" and "Keyframe" buttons.

### Proposed Code Diffs & Replacement Snippets for `avnc.rs`

#### Proposal A: Redesign the Toolbar Quality Slider (Connected State)
*Target location: server/packages/ui/src/views/avnc.rs (Lines 296–340)*

```rust
// BEFORE:
div {
    class: "flex items-center gap-2",
    if is_connected() {
        span { class: "text-[10px] text-[var(--text-secondary)]", "Quality:" }
        input {
            class: "w-20 accent-[var(--accent)]",
            r#type: "range",
            min: "10",
            max: "45",
            value: "{quality}",
            oninput: move |evt| { ... }
        }
        span { class: "text-[10px] text-[var(--text-primary)] w-4 text-center", "{quality}" }
        div { class: "w-[1px] h-3.5 mx-1 bg-[var(--border-subtle)]" }
        button {
            class: "flex items-center justify-center w-6 h-6 rounded transition-colors text-red-500 hover:bg-red-500/10",
            title: "Stop Session",
            onclick: stop_avnc,
            Square { size: 13 }
        }
    } else {
        span { class: "text-[10px] text-[var(--text-secondary)]", "Offline" }
    }
}

// PROPOSED AFTER:
div {
    class: "flex items-center gap-2.5",
    if is_connected() {
        span { class: "text-[10px] uppercase font-bold tracking-wider text-[var(--text-secondary)]", "Encoder Quality" }
        div {
            class: "flex items-center gap-2 px-2.5 py-1 bg-black/30 border border-[var(--border-subtle)] rounded-md backdrop-blur-sm",
            input {
                class: "w-24 premium-range-slider cursor-pointer",
                r#type: "range",
                min: "10",
                max: "45",
                value: "{quality}",
                oninput: move |evt| {
                    if let Ok(v) = evt.value().parse::<u8>() {
                        quality.set(v);
                        let hwid_clone = hwid_slider.clone();
                        spawn(async move {
                            let api_url = AuthState::api_url();
                            if let Some(client) = auth.api_client() {
                                let _ = client
                                    .post(format!("{}/api/clients/{}/avnc", api_url, hwid_clone))
                                    .json(&RemoteDesktopAction::SetParams {
                                        fps: Some(60),
                                        quality: Some(v),
                                    })
                                    .send()
                                    .await;
                            }
                        });
                    }
                }
            }
            span { class: "text-[10px] font-mono font-bold text-[var(--accent)] w-5 text-right", "{quality}" }
        }
        
        div { class: "w-[1px] h-4 mx-1 bg-[var(--border-subtle)]" }
        
        button {
            class: "flex items-center justify-center w-6 h-6 rounded transition-all duration-200 text-red-500 border border-transparent hover:border-red-500/30 hover:bg-red-500/10 hover:shadow-[0_0_8px_rgba(239,68,68,0.25)] hover:scale-105 active:scale-95",
            title: "Terminate Isolated Sandbox Session",
            onclick: stop_avnc,
            Square { size: 12 }
        }
    } else {
        span { class: "text-[10px] font-bold uppercase tracking-wider text-[var(--text-secondary)] px-2 py-0.5 rounded bg-white/5 border border-[var(--border-subtle)]", "Offline Configuration" }
    }
}
```

#### Proposal B: Inject Custom Premium Slider Styles to `<style>` Block
*Target location: server/packages/ui/src/views/avnc.rs (inside the stylesheet string at lines 571–711)*

```css
/* Custom slider track & thumb styles for a highly custom glassmorphic range control */
.premium-range-slider {
    -webkit-appearance: none;
    appearance: none;
    height: 4px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: 2px;
    outline: none;
    transition: background 0.2s;
}
.premium-range-slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 8px var(--accent);
    cursor: pointer;
    transition: transform 0.15s cubic-bezier(0.4, 0, 0.2, 1);
}
.premium-range-slider::-webkit-slider-thumb:hover {
    transform: scale(1.3);
    box-shadow: 0 0 12px var(--accent);
}
.premium-range-slider::-moz-range-thumb {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 8px var(--accent);
    cursor: pointer;
    border: none;
    transition: transform 0.15s cubic-bezier(0.4, 0, 0.2, 1);
}
.premium-range-slider::-moz-range-thumb:hover {
    transform: scale(1.3);
    box-shadow: 0 0 12px var(--accent);
}
```

---

## 4. Live Keylogger View Styling Strategy

### Current Assessment
The keylogger view in `server/packages/ui/src/views/keylogger.rs` is styled with deep onyx solid backdrops (`bg-[#050505]`) and basic CSS inputs. It lacks:
1.  Premium dark glassmorphic styling baseline (uses static white transparency borders instead of `var(--border-subtle)`).
2.  Consistent Amber/Orange glowing accent details (uses standard gray elements, green records, and raw red intercepts).
3.  Card hover/micro-animations on keylog entries.
4.  Beautiful glass inputs for the search text field.

### Styling Strategy Proposals for `keylogger.rs`

1.  **Migrate Background & Header to Premium Glassmorphic Baseline**:
    *   Change container background to `#0a0a0f` matching Remote Desktop and AVNC.
    *   Style the Header wrapper using `bg-[var(--surface-glass)] border-b border-[var(--border-subtle)] backdrop-blur-md` instead of raw transparent borders.

2.  **Redesign Search Box to a Glowing Glass Input**:
    *   Convert search wrapper class to:
        `"flex items-center gap-2 bg-[rgba(20,20,25,0.65)] px-3 py-1.5 rounded-lg border border-[var(--border-subtle)] w-[260px] focus-within:border-[var(--accent)]/40 focus-within:shadow-[0_0_12px_var(--accent-dim)] transition-all duration-300"`
    *   Style the input element inside with a zero border focus and subtle tracking.

3.  **Redesign Control Panel & Action Buttons**:
    *   Standardize the Intercept and Record toggles into high-fidelity status pills with micro-animations.
    *   Replace raw inline style strings with Tailwind classes referencing `var(--accent)`, `var(--surface-hover)`, and interactive scale states (`hover:scale-105 active:scale-95`).

4.  **Stylize Keylog Entry Blocks as Premium Hover Cards**:
    *   Transform `Clipboard`, `Sensitive Input`, `Window`, `UI Error`, and `UI Success` blocks.
    *   Add a custom `<style>` block to the keylogger view defining glowing amber hover cards:
        ```css
        .keylog-card {
            background: rgba(15, 23, 42, 0.25);
            backdrop-filter: blur(12px);
            border: 1px solid var(--border-subtle);
            border-radius: 8px;
            padding: 12px;
            transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
        }
        .keylog-card:hover {
            transform: translateY(-2px);
            border-color: rgba(255, 123, 36, 0.2);
            background: rgba(15, 23, 42, 0.4);
            box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35), 0 0 15px rgba(255, 123, 36, 0.04);
        }
        ```
    *   Highlight **Sensitive Input Fields** (Credential entries) with an amber shield design:
        `"inline-flex items-center gap-2 px-2 py-0.5 rounded bg-[var(--accent-dim)] border border-[var(--accent)]/20 text-[var(--accent)] w-fit backdrop-blur-sm"`
        This completely replaces basic Indigo or Emerald templates with a unified Glowing Amber/Orange theme!

5.  **Upgrade sidecar Local Archive split panel**:
    *   Give the sidecar panel a matching glass backdrop-blur structure, sliding in with a beautiful ease-in-out transition.

### Proposed Code Diffs & Replacement Snippets for `keylogger.rs`

#### Proposal A: Top Header, Search, & Controls Upgrade
*Target location: server/packages/ui/src/views/keylogger.rs (Lines 677–782)*

```rust
// PROPOSED REPLACEMENT:
div {
    class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-[#0a0a0f]",
    
    // Premium Glassmorphic Header
    div {
        class: "flex items-center justify-between px-6 py-4 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)] backdrop-blur-md",
        
        div {
            class: "flex items-center gap-3",
            div {
                class: "w-8 h-8 rounded-lg bg-white/5 flex items-center justify-center border border-[var(--border-subtle)] shadow-[inset_0_1px_1px_rgba(255,255,255,0.05)]",
                Keyboard { size: 15, class: "text-[var(--accent)]" }
            }
            div {
                class: "flex flex-col",
                span { class: "text-sm font-semibold tracking-tight", "{display_name}" }
                span {
                    class: "text-[10px] text-[var(--text-secondary)] flex items-center gap-1.5 font-medium",
                    div {
                        class: format!("status-dot online {}", if ws_connected() { "online pulse-dot" } else { "offline" })
                    }
                    if ws_connected() { "Live Session Active" } else { "Offline / Standby" }
                }
            }
        }
        
        // Smart Glassmorphic Search Box
        div {
            class: "flex items-center gap-2.5 bg-black/40 px-3 py-1.5 rounded-lg border border-[var(--border-subtle)] w-[260px] focus-within:border-[var(--accent)]/40 focus-within:shadow-[0_0_12px_var(--accent-dim)] transition-all duration-300",
            Search { size: 13, class: "text-[var(--text-secondary)]" }
            input {
                class: "bg-transparent border-none outline-none text-xs text-[var(--text-primary)] w-full placeholder-[var(--text-secondary)] font-medium tracking-wide",
                placeholder: "Search keystrokes...",
                value: search_query.clone(),
                oninput: move |e| search_query.set(e.value().clone()),
            }
            if !search_query().is_empty() {
                button {
                    class: "bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:text-[var(--accent)] text-[10px] font-bold transition-colors",
                    onclick: move |_| search_query.set(String::new()),
                    "✕"
                }
            }
        }

        // Smart Glowing Glass Controls
        div {
            class: "flex items-center gap-2 bg-black/30 p-1.25 rounded-xl border border-[var(--border-subtle)] backdrop-blur-sm shadow-md",
            
            // Live Intercept Button (Glowing Amber/Orange States)
            button {
                class: format!("flex items-center gap-2 px-4 py-1.5 rounded-lg text-[11px] font-bold transition-all duration-300 border cursor-pointer {}", 
                    if is_live_streaming() {
                        "bg-[var(--accent-dim)] border-[var(--accent)]/30 text-[var(--accent)] shadow-[0_0_15px_rgba(255,123,36,0.12)] hover:bg-[var(--accent-dim)]/80"
                    } else {
                        "bg-transparent border-transparent text-[var(--text-secondary)] hover:bg-white/5 hover:text-[var(--text-primary)]"
                    }
                ),
                onclick: move |_| {
                    let new_state = !is_live_streaming();
                    is_live_streaming.set(new_state);
                    if new_state { action_sender.send(KeyloggerAction::Start); } else { action_sender.send(KeyloggerAction::Stop); }
                },
                if is_live_streaming() { Square { size: 12 } } else { RadioReceiver { size: 12 } }
                if is_live_streaming() { "STOP INTERCEPT" } else { "LIVE INTERCEPT" }
            }

            div { class: "w-[1px] h-4 bg-[var(--border-subtle)] mx-0.5" }
            
            // Local Log Button (Glowing Orange States)
            button {
                class: format!("flex items-center gap-2 px-4 py-1.5 rounded-lg text-[11px] font-bold transition-all duration-300 border cursor-pointer {}",
                    if is_offline_recording() {
                        "bg-[rgba(249,115,22,0.1)] border-[rgba(249,115,22,0.25)] text-[#f97316] shadow-[0_0_15px_rgba(249,115,22,0.1)] hover:bg-[rgba(249,115,22,0.15)]"
                    } else {
                        "bg-transparent border-transparent text-[var(--text-secondary)] hover:bg-white/5 hover:text-[var(--text-primary)]"
                    }
                ),
                onclick: move |_| {
                    let new_state = !is_offline_recording();
                    is_offline_recording.set(new_state);
                    if new_state { action_sender.send(KeyloggerAction::StartOffline); } else { action_sender.send(KeyloggerAction::StopOffline); }
                },
                if is_offline_recording() { CircleCheck { size: 12 } } else { Database { size: 12 } }
                if is_offline_recording() { "RECORDING ACTIVE" } else { "LOCAL LOG" }
            }

            div { class: "w-[1px] h-4 bg-[var(--border-subtle)] mx-0.5" }

            button {
                class: "flex items-center justify-center w-8 h-8 rounded-lg transition-all duration-200 bg-transparent border border-transparent cursor-pointer text-[var(--text-secondary)] hover:bg-white/5 hover:border-[var(--border-subtle)] hover:text-[var(--text-primary)] disabled:opacity-30",
                disabled: is_fetching_logs(),
                title: "Fetch Local Logs",
                onclick: fetch_logs,
                Download { size: 14 }
            }

            button {
                class: "flex items-center justify-center w-8 h-8 rounded-lg transition-all duration-200 bg-transparent border border-transparent cursor-pointer text-[var(--text-secondary)] hover:bg-red-500/10 hover:border-red-500/20 hover:text-red-400",
                title: "Wipe all logs",
                onclick: move |_| {
                    keystrokes_stream.set(String::new());
                    action_sender.send(KeyloggerAction::ClearOfflineLogs);
                    fetched_offline_logs.set(String::new());
                },
                Trash2 { size: 14 }
            }
        }
    }
    ...
```

#### Proposal B: Styling Keylog Entry Cards to Hover Glass Cards
*Target location: server/packages/ui/src/views/keylogger.rs (Lines 801–914)*

```rust
// PROPOSED CARD LAYOUT MODIFICATION:
for (block_type, content) in filter_blocks(parse_keystrokes(&keystrokes_stream()), &search_query()) {
    match block_type {
        BlockType::Clipboard => rsx! {
            div {
                class: "keylog-card flex flex-col gap-2.5",
                div {
                    class: "inline-flex items-center gap-2 px-2 py-0.5 rounded bg-blue-500/10 border border-blue-500/25 w-fit backdrop-blur-sm",
                    Clipboard { size: 10, class: "text-blue-400" }
                    span { class: "text-[9px] uppercase font-bold tracking-wider text-blue-400", "Clipboard Captured" }
                }
                div {
                    class: "text-[12px] text-blue-100/90 whitespace-pre-wrap pl-3 ml-1 border-l border-blue-500/30 font-mono leading-relaxed bg-blue-500/5 p-2 rounded-md",
                    for token in content {
                        match token {
                            TextToken::Normal(t) => render_highlighted_text(&t, &search_query(), false),
                            TextToken::Erased(t) => render_highlighted_text(&t, &search_query(), true),
                        }
                    }
                }
            }
        },
        BlockType::Sensitive(window, field_type) => rsx! {
            div {
                class: "keylog-card flex flex-col gap-2.5",
                div {
                    // Unified glowing amber shield state replacing basic Indigo/Emerald
                    class: "inline-flex items-center gap-2 px-2.5 py-0.5 rounded bg-[var(--accent-dim)] border border-[var(--accent)]/35 w-fit backdrop-blur-sm shadow-[0_0_8px_rgba(255,123,36,0.06)]",
                    Lock { size: 10, class: "text-[var(--accent)]" }
                    span { class: "text-[9px] uppercase font-bold tracking-wider text-[var(--accent)]", "{window} • {field_type} Input" }
                }
                div {
                    class: "text-[12px] text-amber-100/95 whitespace-pre-wrap pl-3 ml-1 border-l border-[var(--accent)]/40 font-mono font-bold leading-relaxed bg-[var(--accent)]/5 p-2 rounded-md",
                    for token in content {
                        match token {
                            TextToken::Normal(t) => render_highlighted_text(&t, &search_query(), false),
                            TextToken::Erased(t) => render_highlighted_text(&t, &search_query(), true),
                        }
                    }
                }
            }
        },
        BlockType::Window(window) => rsx! {
            div {
                class: "keylog-card flex flex-col gap-2.5",
                div {
                    class: "inline-flex items-center gap-2 px-2 py-0.5 rounded bg-white/5 border border-[var(--border-subtle)] w-fit backdrop-blur-sm",
                    AppWindow { size: 10, class: "text-[var(--text-secondary)]" }
                    span { class: "text-[9px] uppercase font-bold tracking-wider text-[var(--text-secondary)]", "{window}" }
                }
                div {
                    class: "text-[12px] text-[var(--text-primary)]/90 whitespace-pre-wrap pl-3 ml-1 border-l border-[var(--border-subtle)] font-mono leading-relaxed",
                    for token in content {
                        match token {
                            TextToken::Normal(t) => render_highlighted_text(&t, &search_query(), false),
                            TextToken::Erased(t) => render_highlighted_text(&t, &search_query(), true),
                        }
                    }
                }
            }
        },
        BlockType::UiError(button_name, error_msg) => rsx! {
            div {
                class: "keylog-card flex flex-col gap-2.5",
                div {
                    class: "inline-flex items-center gap-2 px-2 py-0.5 rounded bg-red-500/10 border border-red-500/25 w-fit backdrop-blur-sm",
                    Trash2 { size: 10, class: "text-red-400" }
                    span { class: "text-[9px] uppercase font-bold tracking-wider text-red-400", "UI Error Detected" }
                }
                div {
                    class: "text-[12px] text-red-200/90 whitespace-pre-wrap pl-3 ml-1 border-l border-red-500/30 font-mono leading-relaxed bg-red-500/5 p-2.5 rounded-md",
                    span { class: "text-[var(--text-secondary)] block text-[9px] uppercase font-bold tracking-wider mb-1.5", "Triggered by clicking '{button_name}':" }
                    span { class: "font-bold text-red-300", "{error_msg}" }
                }
            }
        },
        BlockType::UiSuccess(button_name, success_msg) => rsx! {
            div {
                class: "keylog-card flex flex-col gap-2.5",
                div {
                    class: "inline-flex items-center gap-2 px-2 py-0.5 rounded bg-emerald-500/10 border border-emerald-500/25 w-fit backdrop-blur-sm",
                    CircleCheck { size: 10, class: "text-emerald-400" }
                    span { class: "text-[9px] uppercase font-bold tracking-wider text-emerald-400", "UI Success Detected" }
                }
                div {
                    class: "text-[12px] text-emerald-200/90 whitespace-pre-wrap pl-3 ml-1 border-l border-emerald-500/30 font-mono leading-relaxed bg-emerald-500/5 p-2.5 rounded-md",
                    span { class: "text-[var(--text-secondary)] block text-[9px] uppercase font-bold tracking-wider mb-1.5", "Triggered by clicking '{button_name}':" }
                    span { class: "font-bold text-emerald-300", "{success_msg}" }
                }
            }
        },
        BlockType::Unknown => rsx! {
            div {
                class: "keylog-card text-[12px] text-[var(--text-primary)]/80 whitespace-pre-wrap pl-3 ml-1 font-mono leading-relaxed border-l border-transparent",
                for token in content {
                    match token {
                        TextToken::Normal(t) => render_highlighted_text(&t, &search_query(), false),
                        TextToken::Erased(t) => render_highlighted_text(&t, &search_query(), true),
                    }
                }
            }
        }
    }
}
```

#### Proposal C: Embed Custom CSS Block into Keylogger Component
*Target location: server/packages/ui/src/views/keylogger.rs (to be added as style tag in rsx! at bottom of component)*

```rust
style {
    "
    .keylog-card {{
        background: rgba(15, 23, 42, 0.25);
        backdrop-filter: blur(12px);
        -webkit-backdrop-filter: blur(12px);
        border: 1px solid var(--border-subtle);
        border-radius: 8px;
        padding: 14px;
        transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
    }}
    .keylog-card:hover {{
        transform: translateY(-2px);
        border-color: rgba(255, 123, 36, 0.25);
        background: rgba(15, 23, 42, 0.45);
        box-shadow: 0 12px 30px rgba(0, 0, 0, 0.45), 0 0 20px rgba(255, 123, 36, 0.05);
    }}
    "
}
```

---

## 5. Verification Plan

To verify implementation, execute the following actions:
1.  **Dioxus Cargo Build**: Compile and lint the `ui` package locally:
    ```powershell
    cargo check --package ui
    ```
2.  **Visual Audit**: Launch the client UI and verify that:
    *   The `AVNC` slider renders as a highly interactive glowing amber slider thumb when active.
    *   The `Keylogger` live stream logs render as glowing glass cards with beautiful micro-hover elevation effects.
    *   The Keylogger search box transitions to an amber borders highlight smoothly on click.
    *   All buttons respond to hover and active transitions without visual stutter or layout shifting.
