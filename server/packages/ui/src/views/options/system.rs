use dioxus::prelude::*;
use lucide_dioxus::{HardDrive, Settings2, Keyboard, Info};
use shared::models::shell::ShellType;

#[component]
pub fn SystemTab(
    hwid: String,
    system_status: Signal<String>,
    updates_enabled: Signal<bool>,
    caps_lock_on: Signal<bool>,
    cd_tray_open: Signal<bool>,
    on_delete_connection: EventHandler<()>,
    on_dispatch_cmd: EventHandler<(ShellType, String)>,
) -> Element {
    rsx! {
        h3 { style: "margin: 0 0 1rem 0; font-size: 1.1rem; font-weight: 600; color: #f8fafc; border-bottom: 1px solid rgba(255, 255, 255, 0.05); padding-bottom: 0.4rem;",
            "System Actions & Control"
        }
        
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            
            // Row 1: Connection Lifespan
            div { style: "display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; gap: 10px;",
                    span { style: "color: #d97706; display: flex;", HardDrive { size: 16 } }
                    span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;", "Client Connection" }
                    span { 
                        style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
                        title: "Terminate or restore the target client connection lifecycles.",
                        Info { size: 14 }
                     }
                    span { 
                        style: format!("font-size: 0.72rem; padding: 2px 8px; border-radius: 9999px; margin-left: 8px; font-weight: 500; {}",
                            if system_status() == "Normal Operation" { "background: rgba(16, 185, 129, 0.1); color: #10b981;" } else { "background: rgba(239, 68, 68, 0.1); color: #ef4444;" }
                        ),
                        "{system_status}"
                    }
                }
                div { style: "display: flex; gap: 8px;",
                    button {
                        style: "padding: 0.35rem 0.75rem; border: none; border-radius: 6px; background: #dc2626; color: white; font-weight: 600; font-size: 0.78rem; cursor: pointer; transition: background 0.15s; hover:background: #b91c1c;",
                        onclick: move |_| {
                            on_delete_connection.call(());
                        },
                        "Delete"
                    }
                    button {
                        style: "padding: 0.35rem 0.75rem; border: 1px solid rgba(16, 185, 129, 0.2); border-radius: 6px; background: rgba(16, 185, 129, 0.08); color: #10b981; font-weight: 600; font-size: 0.78rem; cursor: pointer; transition: all 0.15s; hover:background: rgba(16, 185, 129, 0.15);",
                        onclick: move |_| system_status.set("Normal Operation".to_string()),
                        "Restore"
                    }
                }
            }
            
            // Row 2: Windows Updates
            div { style: "display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; gap: 10px;",
                    span { style: "color: #d97706; display: flex;", Settings2 { size: 16 } }
                    span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;", "Windows Updates" }
                    span { 
                        style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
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
                    span {
                        class: "switch-track",
                        span {
                            class: "switch-thumb"
                        }
                    }
                }
            }
            
            // Row 3: Caps Lock
            div { style: "display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; gap: 10px;",
                    span { style: "color: #d97706; display: flex;", Keyboard { size: 16 } }
                    span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;", "Caps Lock State" }
                    span { 
                        style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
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
                    span {
                        class: "switch-track",
                        span {
                            class: "switch-thumb"
                        }
                    }
                }
            }
            
            // Row 4: CD Tray
            div { style: "display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; gap: 10px;",
                    span { style: "color: #d97706; display: flex;", HardDrive { size: 16 } }
                    span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;", "Optical CD Tray" }
                    span { 
                        style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
                        title: "Remotely open or close the optical CD/DVD tray on target host hardware.",
                        Info { size: 14 }
                    }
                }
                label {
                    class: "switch-container",
                    input {
                        r#type: "checkbox",
                        class: "switch-input",
                        checked: cd_tray_open(),
                        onchange: move |_| {
                            let next_val = !cd_tray_open();
                            cd_tray_open.set(next_val);
                            let cmd = if next_val {
                                "(New-Object -ComObject WMPlayer.OCX).cdromCollection.Item(0).Eject()"
                            } else {
                                "$mci = Add-Type -MemberDefinition '[DllImport(\"winmm.dll\")] public static extern int mciSendString(string lpstrCommand, string lpstrReturnString, int uReturnLength, int hwndCallback);' -Name 'Mci' -Namespace 'Win32' -Passthru -ErrorAction SilentlyContinue; [Win32.Mci]::mciSendString('set cdaudio door closed', $null, 0, 0)"
                            };
                            on_dispatch_cmd.call((ShellType::Powershell, cmd.to_string()));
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
