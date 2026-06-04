use dioxus::prelude::*;
use lucide_dioxus::{Code, Info, Terminal, Bell};
use shared::models::shell::ShellType;
use super::discovery::DISCOVERY_SCRIPT;

#[component]
pub fn ScriptingTab(
    hwid: String,
    script_lang: Signal<String>,
    script_code: Signal<String>,
    terminal_output: Signal<Vec<String>>,
    notify_enabled: Signal<bool>,
    on_execute_script: EventHandler<()>,
    on_clear_terminal: EventHandler<()>,
    on_dispatch_cmd: EventHandler<(ShellType, String)>,
) -> Element {
    rsx! {
        h3 { class: "m-0 mb-4 text-lg font-semibold text-[var(--text-primary)] border-b border-[var(--border-subtle)] pb-2",
            "Advanced Scripts & Tasks"
        }
        
        div { class: "flex flex-col gap-3",
            
            // Row 1: Script Execution
            div { class: "flex flex-col gap-3 p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center justify-between",
                    div { class: "flex items-center gap-2.5",
                        Code { size: 18, class: "text-[var(--accent)]" }
                        span { class: "text-sm font-medium text-[var(--text-primary)]", "Script Execution Console" }
                        span { 
                            class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                            title: "Run custom VBS, Javascript, Batch, or PowerShell scripts directly on the host.",
                            Info { size: 14 }
                        }
                    }
                    div { class: "flex items-center gap-2",
                        select {
                            class: "w-[120px] bg-[rgba(0,0,0,0.2)] border border-[var(--border-subtle)] focus:border-[var(--accent)] rounded px-2 py-1.5 text-xs text-[var(--text-primary)] outline-none transition-colors",
                            value: "{script_lang}",
                            onchange: move |e| {
                                let val = e.value();
                                script_lang.set(val.clone());
                                if val == "powershell" {
                                    script_code.set("# Input script here\nGet-Process | Select-Object -First 10".to_string());
                                } else if val == "cmd" {
                                    script_code.set("@echo off\nsysteminfo | findstr /B /C:\"OS Name\"".to_string());
                                } else if val == "vbscript" {
                                    script_code.set("MsgBox \"This is a VBScript popup message!\", 64, \"Message Alert\"".to_string());
                                } else if val == "javascript" {
                                    script_code.set("console.log(\"NodeJS context script execution\");".to_string());
                                }
                            },
                            option { value: "powershell", "PowerShell" }
                            option { value: "cmd", "CMD / Batch" }
                            option { value: "vbscript", "VBScript" }
                            option { value: "javascript", "Javascript" }
                        }
                        button {
                            class: "px-4 py-1.5 text-xs font-semibold rounded bg-[var(--accent)]/10 text-[var(--accent)] border border-[var(--accent)]/30 hover:bg-[var(--accent)] hover:text-white hover:border-transparent transition-colors cursor-pointer",
                            onclick: move |_| on_execute_script.call(()),
                            "Execute"
                        }
                    }
                }
                textarea {
                    class: "w-full h-[120px] p-2 bg-[#05070a] border border-[var(--border-subtle)] focus:border-[var(--accent)] rounded font-mono text-emerald-300 text-[11px] leading-relaxed resize-none outline-none transition-colors",
                    value: "{script_code}",
                    oninput: move |e| script_code.set(e.value())
                }
                // Terminal output
                div { class: "flex flex-col gap-1.5 border-t border-[var(--border-subtle)] pt-3",
                    div { class: "flex justify-between items-center",
                        span { class: "text-[10px] font-semibold text-[var(--text-secondary)] uppercase tracking-wider flex items-center gap-1.5",
                            Terminal { size: 12 }
                            "CONSOLE OUTPUT"
                        }
                        button {
                            class: "bg-transparent border-none text-[var(--text-secondary)] text-[10px] uppercase tracking-wider cursor-pointer hover:text-[var(--text-primary)] transition-colors",
                            onclick: move |_| on_clear_terminal.call(()),
                            "Clear"
                        }
                    }
                    div { 
                        class: "h-[80px] bg-[#05070a] border border-[var(--border-subtle)] rounded p-2 overflow-y-auto font-mono text-[11px] flex flex-col gap-1",
                        if terminal_output().is_empty() {
                            span { class: "text-zinc-600", "Console idle. Awaiting script execution..." }
                        } else {
                            for line in terminal_output() {
                                span { 
                                    class: if line.starts_with("[+]") {
                                        "text-emerald-400"
                                    } else if line.starts_with("[~]") {
                                        "text-[var(--accent)]"
                                    } else if line.starts_with("[*]") {
                                        "text-amber-400"
                                    } else {
                                        "text-zinc-300"
                                    },
                                    "{line}"
                                }
                            }
                        }
                    }
                }
            }
            
            // Row 2: Windows Tray Notify Toggle
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    Bell { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Windows Tray Notify" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Enable or disable desktop tray bubble notifications on the target system.",
                        Info { size: 14 }
                    }
                }
                label {
                    class: "switch-container",
                    input {
                        r#type: "checkbox",
                        class: "switch-input",
                        checked: notify_enabled(),
                        onchange: move |_| {
                            let next_val = !notify_enabled();
                            notify_enabled.set(next_val);
                            let cmd = if next_val {
                                format!(r#"
Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name EnableBalloonTips -Value 1 -Type DWord -ErrorAction SilentlyContinue
[void] [System.Reflection.Assembly]::LoadWithPartialName('System.Windows.Forms')
$notification = New-Object System.Windows.Forms.NotifyIcon
$notification.Icon = [System.Drawing.SystemIcons]::Information
$notification.BalloonTipTitle = 'System Alert'
$notification.BalloonTipText = 'Windows Tray Notifications Enabled successfully.'
$notification.Visible = $true
$notification.ShowBalloonTip(5000)
{}
"#, DISCOVERY_SCRIPT)
                            } else {
                                format!(r#"
Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name EnableBalloonTips -Value 0 -Type DWord -ErrorAction SilentlyContinue
[void] [System.Reflection.Assembly]::LoadWithPartialName('System.Windows.Forms')
$notification = New-Object System.Windows.Forms.NotifyIcon
$notification.Icon = [System.Drawing.SystemIcons]::Warning
$notification.BalloonTipTitle = 'System Alert'
$notification.BalloonTipText = 'Windows Tray Notifications Disabled successfully.'
$notification.Visible = $true
$notification.ShowBalloonTip(5000)
{}
"#, DISCOVERY_SCRIPT)
                            };
                            on_dispatch_cmd.call((ShellType::Powershell, cmd));
                        }
                    }
                    span { class: "switch-track", span { class: "switch-thumb" } }
                }
            }
        }
    }
}
