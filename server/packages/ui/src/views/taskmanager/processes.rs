use dioxus::prelude::*;
use shared::models::taskmanager::ProcessInfo;
use lucide_dioxus::{CircleX, Copy, Search, Terminal, Hash, User, Cpu, Layers};

#[derive(PartialEq, Clone, Copy)]
enum SortColumn {
    None,
    Name,
    Pid,
    User,
    Cpu,
    Memory,
}

#[component]
pub fn ProcessesTab(processes: Vec<ProcessInfo>, on_kill: EventHandler<u32>) -> Element {
    let mut search_query = use_signal(String::new);
    let mut sort_column = use_signal(|| SortColumn::None);
    let mut sort_ascending = use_signal(|| true);

    let mut ctx_show = use_signal(|| false);
    let mut ctx_x = use_signal(|| 0.0f64);
    let mut ctx_y = use_signal(|| 0.0f64);
    let mut selected_process = use_signal(|| None::<(u32, String)>);

    // Toggle sorting direction or active column
    let mut toggle_sort = move |col: SortColumn| {
        if sort_column() == col {
            sort_ascending.toggle();
        } else {
            sort_column.set(col);
            sort_ascending.set(true);
        }
    };

    // Compute the filtered and sorted process list dynamically on every render
    let filtered_and_sorted = {
        let mut list = processes.clone();
        let query = search_query().to_lowercase();
        
        // 1. Search Filter
        if !query.is_empty() {
            list.retain(|p| {
                p.name.to_lowercase().contains(&query)
                    || p.pid.to_string().contains(&query)
                    || p.user.to_lowercase().contains(&query)
            });
        }
        
        // 2. Column Sorting
        let col = sort_column();
        let asc = sort_ascending();
        if col != SortColumn::None {
            list.sort_by(|a, b| {
                let cmp = match col {
                    SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    SortColumn::Pid => a.pid.cmp(&b.pid),
                    SortColumn::User => a.user.to_lowercase().cmp(&b.user.to_lowercase()),
                    SortColumn::Cpu => a.cpu_usage.partial_cmp(&b.cpu_usage).unwrap_or(std::cmp::Ordering::Equal),
                    SortColumn::Memory => a.memory_bytes.cmp(&b.memory_bytes),
                    SortColumn::None => std::cmp::Ordering::Equal,
                };
                if asc {
                    cmp
                } else {
                    cmp.reverse()
                }
            });
        }
        
        list
    };

    rsx! {
        div {
            style: "display: flex; flex-direction: column; height: 100%; gap: 12px; padding: 0 16px 16px 16px; box-sizing: border-box; position: relative;",
            onclick: move |_| {
                ctx_show.set(false);
            },
            
            // Search toolbar
            div {
                style: "display: flex; justify-content: space-between; align-items: center; gap: 16px;",
                div { style: "display: flex; flex-direction: column; gap: 2px;",
                    span { style: "font-size: 13px; font-weight: 600; color: var(--text-primary); letter-spacing: -0.01em;", 
                        "Running Processes ({filtered_and_sorted.len()})" 
                    }
                    span { style: "font-size: 11px; color: var(--text-secondary);", "Interact, sort, and inspect active execution units" }
                }
                
                // Search Input
                div {
                    style: "position: relative; width: 280px;",
                    input {
                        class: "premium-text-input",
                        style: "width: 100%; padding: 6px 10px 6px 32px; font-size: 12px; border-radius: 4px; box-sizing: border-box;",
                        placeholder: "Search process name, PID, user...",
                        value: "{search_query}",
                        oninput: move |evt| search_query.set(evt.value().clone()),
                    }
                    div {
                        style: "position: absolute; left: 10px; top: 50%; transform: translateY(-50%); display: flex; align-items: center; color: var(--text-secondary); pointer-events: none;",
                        Search { size: 13 }
                    }
                }
            }
            
            div {
                class: "glass-panel-solid",
                style: "flex: 1; overflow-y: auto; border-radius: 4px; box-shadow: inset 0 2px 4px rgba(0, 0, 0, 0.2);",
                table {
                    style: "width: 100%; border-collapse: collapse; text-align: left;",
                    thead {
                        style: "position: sticky; top: 0; background: var(--surface-solid); backdrop-filter: blur(8px); z-index: 10;",
                        tr {
                            th { 
                                style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle); cursor: pointer; user-select: none;",
                                onclick: move |_| toggle_sort(SortColumn::Name),
                                div { style: "display: flex; align-items: center; gap: 6px;",
                                    Terminal { size: 11 }
                                    span { "Name" }
                                    if sort_column() == SortColumn::Name {
                                        span { style: "color: var(--accent); font-size: 10px; margin-left: 2px;", if sort_ascending() { "▲" } else { "▼" } }
                                    }
                                }
                            }
                            th { 
                                style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle); cursor: pointer; user-select: none;",
                                onclick: move |_| toggle_sort(SortColumn::Pid),
                                div { style: "display: flex; align-items: center; gap: 6px;",
                                    Hash { size: 11 }
                                    span { "PID" }
                                    if sort_column() == SortColumn::Pid {
                                        span { style: "color: var(--accent); font-size: 10px; margin-left: 2px;", if sort_ascending() { "▲" } else { "▼" } }
                                    }
                                }
                            }
                            th { 
                                style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle); cursor: pointer; user-select: none;",
                                onclick: move |_| toggle_sort(SortColumn::User),
                                div { style: "display: flex; align-items: center; gap: 6px;",
                                    User { size: 11 }
                                    span { "User" }
                                    if sort_column() == SortColumn::User {
                                        span { style: "color: var(--accent); font-size: 10px; margin-left: 2px;", if sort_ascending() { "▲" } else { "▼" } }
                                    }
                                }
                            }
                            th { 
                                style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle); cursor: pointer; user-select: none;",
                                onclick: move |_| toggle_sort(SortColumn::Cpu),
                                div { style: "display: flex; align-items: center; gap: 6px;",
                                    Cpu { size: 11 }
                                    span { "CPU" }
                                    if sort_column() == SortColumn::Cpu {
                                        span { style: "color: var(--accent); font-size: 10px; margin-left: 2px;", if sort_ascending() { "▲" } else { "▼" } }
                                    }
                                }
                            }
                            th { 
                                style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle); cursor: pointer; user-select: none;",
                                onclick: move |_| toggle_sort(SortColumn::Memory),
                                div { style: "display: flex; align-items: center; gap: 6px;",
                                    Layers { size: 11 }
                                    span { "Memory" }
                                    if sort_column() == SortColumn::Memory {
                                        span { style: "color: var(--accent); font-size: 10px; margin-left: 2px;", if sort_ascending() { "▲" } else { "▼" } }
                                    }
                                }
                            }
                        }
                    }
                    tbody {
                        for process in filtered_and_sorted {
                            tr {
                                class: "client-row",
                                style: "border-bottom: 1px solid var(--border-subtle); cursor: context-menu;",
                                oncontextmenu: {
                                    let pid = process.pid;
                                    let name = process.name.clone();
                                    move |e| {
                                        e.prevent_default();
                                        e.stop_propagation();
                                        selected_process.set(Some((pid, name.clone())));
                                        let coords = e.page_coordinates();
                                        ctx_x.set(coords.x);
                                        ctx_y.set(coords.y);
                                        ctx_show.set(true);
                                    }
                                },
                                td { style: "padding: 8px 16px; font-weight: 500; color: var(--text-primary); font-size: 13px; display: flex; align-items: center; gap: 8px;",
                                    Terminal { size: 12, class: "opacity-80 text-[var(--accent)]" }
                                    "{process.name}"
                                }
                                td { style: "padding: 8px 16px; font-family: monospace; font-size: 12px; color: var(--text-secondary);", "{process.pid}" }
                                td { style: "padding: 8px 16px; color: var(--text-primary); font-size: 13px;", "{process.user}" }
                                
                                // Beautiful dynamic CPU Progress Indicator
                                td { 
                                    style: "padding: 8px 16px; width: 140px;",
                                    div {
                                        style: "display: flex; flex-direction: column; gap: 4px;",
                                        div {
                                            style: "display: flex; justify-content: space-between; align-items: center; font-family: monospace; font-size: 12px; color: var(--text-primary);",
                                            span { "{process.cpu_usage:.1}%" }
                                        }
                                        div {
                                            style: "width: 100%; height: 4px; background: rgba(255,255,255,0.04); border-radius: 2px; overflow: hidden;",
                                            div {
                                                style: format!(
                                                    "width: {}%; height: 100%; background: {}; border-radius: 2px; transition: width 0.3s ease;",
                                                    process.cpu_usage.min(100.0),
                                                    if process.cpu_usage > 50.0 { "var(--severity-high)" }
                                                    else if process.cpu_usage > 15.0 { "var(--severity-medium)" }
                                                    else { "var(--status-online)" }
                                                )
                                            }
                                        }
                                    }
                                }
                                
                                // Beautiful dynamic Memory Progress Indicator
                                td { 
                                    style: "padding: 8px 16px; width: 160px;",
                                    div {
                                        style: "display: flex; flex-direction: column; gap: 4px;",
                                        div {
                                            style: "display: flex; justify-content: space-between; align-items: center; font-family: monospace; font-size: 12px; color: var(--text-primary);",
                                            span { "{process.memory_bytes / 1024 / 1024} MB" }
                                        }
                                        div {
                                            style: "width: 100%; height: 4px; background: rgba(255,255,255,0.04); border-radius: 2px; overflow: hidden;",
                                            div {
                                                style: format!(
                                                    "width: {}%; height: 100%; background: linear-gradient(90deg, #3b82f6, var(--status-online)); border-radius: 2px; transition: width 0.3s ease;",
                                                    ((process.memory_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) * 100.0).min(100.0) // scaled to 1GB
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Beautiful fixed client-style Context Menu popup
            if ctx_show() {
                div {
                    class: "fixed w-56 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[200] font-['Inter'] flex flex-col shadow-black/50 text-[var(--text-primary)]",
                    style: "left: {ctx_x()}px; top: {ctx_y()}px;",
                    onclick: move |e| e.stop_propagation(),
                    
                    div { class: "px-3 py-1 text-[10px] font-semibold text-[var(--text-secondary)] uppercase tracking-wider mb-0.5", "Process Actions" }
                    
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-red-500 hover:bg-red-500/10 hover:text-red-400 text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            if let Some((pid, _)) = selected_process() {
                                on_kill.call(pid);
                            }
                        },
                        CircleX { size: 14 }
                        span { "End Task" }
                    }
                    div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }
                    
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            if let Some((pid, _)) = selected_process() {
                                let js = format!("navigator.clipboard.writeText('{}');", pid);
                                let _ = document::eval(&js);
                            }
                        },
                        Copy { size: 14 }
                        span { "Copy PID" }
                    }
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            if let Some((_, name)) = selected_process() {
                                let js = format!("navigator.clipboard.writeText('{}');", name);
                                let _ = document::eval(&js);
                            }
                        },
                        Copy { size: 14 }
                        span { "Copy Process Name" }
                    }
                    div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }
                    
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            if let Some((_, name)) = selected_process() {
                                let js = format!("window.open('https://www.google.com/search?q={}');", name);
                                let _ = document::eval(&js);
                            }
                        },
                        Search { size: 14 }
                        span { "Search Online" }
                    }
                }
            }
        }
    }
}

