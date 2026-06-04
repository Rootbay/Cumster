use dioxus::prelude::*;
use lucide_dioxus::{HardDrive, Settings2, Keyboard, Info, Power};
use shared::models::shell::ShellType;

#[component]
pub fn SystemTab(
    hwid: String,
    system_status: Signal<String>,
    updates_enabled: Signal<bool>,
    caps_lock_on: Signal<bool>,
    on_delete_connection: EventHandler<()>,
    on_dispatch_cmd: EventHandler<(ShellType, String)>,
) -> Element {
    rsx! {
        h3 { class: "m-0 mb-4 text-lg font-semibold text-[var(--text-primary)] border-b border-[var(--border-subtle)] pb-2",
            "System Actions & Control"
        }
        
        div { class: "flex flex-col gap-3",
            
            // Row 1: Connection Lifespan
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    HardDrive { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Client Connection" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Terminate or restore the target client connection lifecycles.",
                        Info { size: 14 }
                     }
                    span { 
                        class: format!("text-[10px] px-2 py-0.5 rounded ml-2 font-semibold uppercase tracking-wider {}",
                            if system_status() == "Normal Operation" { "bg-emerald-500/10 text-emerald-400" } else { "bg-red-500/10 text-red-400" }
                        ),
                        "{system_status}"
                    }
                }
                div { class: "flex gap-2",
                    button {
                        class: "px-3 py-1.5 rounded bg-red-500/10 hover:bg-red-500/20 text-red-400 text-xs font-semibold transition-colors border border-red-500/20 cursor-pointer",
                        onclick: move |_| {
                            on_delete_connection.call(());
                        },
                        "Delete"
                    }
                    button {
                        class: "px-3 py-1.5 rounded bg-emerald-500/10 hover:bg-emerald-500/20 text-emerald-400 text-xs font-semibold transition-colors border border-emerald-500/20 cursor-pointer",
                        onclick: move |_| system_status.set("Normal Operation".to_string()),
                        "Restore"
                    }
                }
            }
            
            // Row 2: Windows Updates
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    Settings2 { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Windows Updates" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Block or allow background Windows Updates from modifying target configurations.",
                        Info { size: 14 }
                    }
                }
                label {
                    class: "switch-container",
                    input {
                        r#type: "checkbox",
                        class: "switch-input",
                        checked: updates_enabled(),
                        onchange: move |_| {
                            let next_val = !updates_enabled();
                            updates_enabled.set(next_val);
                            let cmd = if next_val {
                                "Start-Service -Name wuauserv; Set-Service -Name wuauserv -StartupType Automatic;"
                            } else {
                                "Stop-Service -Name wuauserv -Force; Set-Service -Name wuauserv -StartupType Disabled;"
                            };
                            on_dispatch_cmd.call((ShellType::Powershell, cmd.to_string()));
                        }
                    }
                    span { class: "switch-track", span { class: "switch-thumb" } }
                }
            }
            
            // Row 3: Caps Lock
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    Keyboard { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Caps Lock State" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Toggles the target machine's Caps Lock status light and keyboard typing state.",
                        Info { size: 14 }
                    }
                }
                label {
                    class: "switch-container",
                    input {
                        r#type: "checkbox",
                        class: "switch-input",
                        checked: caps_lock_on(),
                        onchange: move |_| {
                            let next_val = !caps_lock_on();
                            caps_lock_on.set(next_val);
                            let cmd = format!(
                                "$desired = {}; $current = $false; try {{ $type = [Win32.Win32KB] -as [type]; if (-not $type) {{ $sig = '[DllImport(\"user32.dll\")] public static extern short GetKeyState(int nVirtKey);'; $type = Add-Type -MemberDefinition $sig -Name \"Win32KB\" -Namespace \"Win32\" -Passthru -ErrorAction SilentlyContinue }}; if ($type) {{ $state = $type::GetKeyState(0x14); $current = ($state -band 0x1) -eq 1 }} else {{ $current = [System.Console]::CapsLock }} }} catch {{ try {{ $current = [System.Console]::CapsLock }} catch {{ $current = $false }} }}; if ($current -ne $desired) {{ (New-Object -ComObject WScript.Shell).SendKeys('{{CAPSLOCK}}'); Start-Sleep -Milliseconds 300 }};",
                                if next_val { "$true" } else { "$false" }
                            );
                            on_dispatch_cmd.call((ShellType::Powershell, cmd));
                        }
                    }
                    span { class: "switch-track", span { class: "switch-thumb" } }
                }
            }
            
            // Row 4: Power Controls (Replaces CD Tray)
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    Power { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Power Controls" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Instantly change the power state of the target computer.",
                        Info { size: 14 }
                    }
                }
                div { class: "flex gap-2",
                    button {
                        class: "px-3 py-1.5 rounded bg-[var(--surface-hover)] hover:bg-[var(--accent)] hover:text-white text-[var(--text-primary)] text-xs font-semibold transition-colors border border-[var(--border-subtle)] hover:border-transparent cursor-pointer",
                        onclick: move |_| on_dispatch_cmd.call((ShellType::Cmd, "shutdown /l /f".to_string())),
                        "Logoff"
                    }
                    button {
                        class: "px-3 py-1.5 rounded bg-[var(--surface-hover)] hover:bg-[var(--accent)] hover:text-white text-[var(--text-primary)] text-xs font-semibold transition-colors border border-[var(--border-subtle)] hover:border-transparent cursor-pointer",
                        onclick: move |_| on_dispatch_cmd.call((ShellType::Cmd, "shutdown /r /t 0 /f".to_string())),
                        "Reboot"
                    }
                    button {
                        class: "px-3 py-1.5 rounded bg-red-500/10 hover:bg-red-500 hover:text-white text-red-400 text-xs font-semibold transition-colors border border-red-500/20 hover:border-transparent cursor-pointer",
                        onclick: move |_| on_dispatch_cmd.call((ShellType::Cmd, "shutdown /s /t 0 /f".to_string())),
                        "Shutdown"
                    }
                }
            }
        }
    }
}
