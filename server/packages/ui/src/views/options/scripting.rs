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
        h3 { style: "margin: 0 0 1rem 0; font-size: 1.1rem; font-weight: 600; color: #f8fafc; border-bottom: 1px solid rgba(255, 255, 255, 0.05); padding-bottom: 0.4rem;",
            "Advanced Scripts & Tasks"
        }
        
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            
            // Row 1: Script Execution
            div { style: "display: flex; flex-direction: column; gap: 8px; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: #d97706; display: flex;", Code { size: 16 } }
                        span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;", "Script Execution Console" }
                        span { 
                            style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
                            title: "Run custom VBS, Javascript, Batch, or PowerShell scripts directly on the host.",
                            Info { size: 14 }
                        }
                    }
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        // Premium Dropdown: Language Selection
                        select {
                            class: "premium-select",
                            style: "width: 120px;",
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
                            style: "padding: 0.35rem 1rem; border-radius: 6px; border: none; background: #d97706; color: white; font-weight: 600; font-size: 0.78rem; cursor: pointer; transition: background 0.15s; hover:background: #b45309;",
                            onclick: move |_| on_execute_script.call(()),
                            "Execute"
                        }
                    }
                }
                textarea {
                    class: "premium-input premium-input-mono",
                    style: "width: 100%; height: 90px; padding: 0.5rem; color: #a7f3d0; font-size: 0.78rem; line-height: 1.4; resize: none; box-sizing: border-box;",
                    value: "{script_code}",
                    oninput: move |e| script_code.set(e.value())
                }
                // Terminal output
                div { style: "display: flex; flex-direction: column; gap: 4px; border-top: 1px solid rgba(255,255,255,0.03); padding-top: 6px;",
                    div { style: "display: flex; justify-content: space-between; align-items: center;",
                        span { style: "font-size: 0.7rem; font-weight: 600; color: #475569; display: flex; align-items: center; gap: 4px;",
                            Terminal { size: 10 }
                            "CONSOLE OUTPUT"
                        }
                        button {
                            style: "background: transparent; border: none; color: #475569; font-size: 0.65rem; cursor: pointer; hover:color: #94a3b8;",
                            onclick: move |_| on_clear_terminal.call(()),
                            "Clear"
                        }
                    }
                    div { 
                        style: "height: 60px; background: #05070a; border: 1px solid rgba(255,255,255,0.02); border-radius: 6px; padding: 0.4rem; overflow-y: auto; font-family: monospace; font-size: 0.72rem; display: flex; flex-direction: column; gap: 2px; box-sizing: border-box;",
                        if terminal_output().is_empty() {
                            span { style: "color: #3f3f46;", "Console idle. Awaiting script execution..." }
                        } else {
                            for line in terminal_output() {
                                span { 
                                    style: if line.starts_with("[+]") {
                                        "color: #10b981;"
                                    } else if line.starts_with("[~]") {
                                        "color: #d97706;"
                                    } else if line.starts_with("[*]") {
                                        "color: #fbbf24;"
                                    } else {
                                        "color: #d4d4d8;"
                                    },
                                    "{line}"
                                }
                            }
                        }
                    }
                }
            }
            
            // Row 2: Windows Tray Notify Toggle
            div { style: "display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; gap: 10px;",
                    span { style: "color: #d97706; display: flex;", Bell { size: 16 } }
                    span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;", "Windows Tray Notify" }
                    span { 
                        style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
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
                    span {
                        class: "switch-track",
                        span {
                            class: "switch-thumb"
                        }
                    }
                }
            }
        }
    }
}
