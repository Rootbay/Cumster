use dioxus::prelude::*;
use lucide_dioxus::{BookmarkPlus, FileText, Key, Shield};

#[component]
pub fn TemplateRibbon(
    on_append: EventHandler<&'static str>,
) -> Element {
    rsx! {
        div { 
            style: "display: flex; align-items: center; gap: 8px; margin-bottom: 0.85rem; overflow-x: auto; padding-bottom: 4px;",
            span { style: "font-size: 0.72rem; font-weight: 600; color: #475569; text-transform: uppercase; letter-spacing: 0.5px; margin-right: 4px; white-space: nowrap;",
                "Quick Templates:"
            }
            button {
                style: "display: inline-flex; align-items: center; gap: 4px; padding: 0.35rem 0.75rem; border-radius: 9999px; background: rgba(217, 119, 6, 0.10); border: 1px solid rgba(217, 119, 6, 0.18); color: #d97706; font-size: 0.78rem; font-weight: 500; cursor: pointer; transition: all 0.2s; white-space: nowrap; hover:background: rgba(217, 119, 6, 0.18); hover:scale: 1.02;",
                onclick: move |_| on_append.call("### 🔑 Credentials\n- Username: \n- Password: \n- Domain: \n- NT Hash: \n- Description: \n"),
                Key { size: 12 }
                "Credentials"
            }
            button {
                style: "display: inline-flex; align-items: center; gap: 4px; padding: 0.35rem 0.75rem; border-radius: 9999px; background: rgba(16, 185, 129, 0.08); border: 1px solid rgba(16, 185, 129, 0.15); color: #10b981; font-size: 0.78rem; font-weight: 500; cursor: pointer; transition: all 0.2s; white-space: nowrap; hover:background: rgba(16, 185, 129, 0.15); hover:scale: 1.02;",
                onclick: move |_| on_append.call("### 🛡️ AV / EDR / Security Auditing\n- Installed Antivirus: \n- EDR Suite: \n- Firewall Status: \n- Defenses Active: \n"),
                Shield { size: 12 }
                "AV / EDR"
            }
            button {
                style: "display: inline-flex; align-items: center; gap: 4px; padding: 0.35rem 0.75rem; border-radius: 9999px; background: rgba(245, 158, 11, 0.08); border: 1px solid rgba(245, 158, 11, 0.15); color: #f59e0b; font-size: 0.78rem; font-weight: 500; cursor: pointer; transition: all 0.2s; white-space: nowrap; hover:background: rgba(245, 158, 11, 0.15); hover:scale: 1.02;",
                onclick: move |_| on_append.call("### 📌 Active Persistence\n- Method Type: \n- Registry Keys/Paths: \n- Scheduled Task Name: \n- Trigger/Frequency: \n"),
                BookmarkPlus { size: 12 }
                "Persistence"
            }
            button {
                style: "display: inline-flex; align-items: center; gap: 4px; padding: 0.35rem 0.75rem; border-radius: 9999px; background: rgba(120, 113, 108, 0.14); border: 1px solid rgba(120, 113, 108, 0.22); color: #a8a29e; font-size: 0.78rem; font-weight: 500; cursor: pointer; transition: all 0.2s; white-space: nowrap; hover:background: rgba(120, 113, 108, 0.22); hover:scale: 1.02;",
                onclick: move |_| on_append.call("### 🎯 Objectives & Checklist\n- [ ] Initial Foothold Established\n- [ ] Active Directory Enumeration\n- [ ] Privilege Escalation Achieved\n- [ ] Persistent Backdoor Placed\n- [ ] Lateral Movement Initiated\n"),
                FileText { size: 12 }
                "Checklist"
            }
        }
    }
}
