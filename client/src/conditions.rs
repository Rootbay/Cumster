use crate::config::{Condition, ConditionAction, ConditionType};
use std::path::Path;
use tracing::info;

#[cfg(windows)]
fn check_process_exists(targets: &[&str]) -> bool {
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::Foundation::CloseHandle;

    unsafe {
        let snapshot = match CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            Ok(h) => h,
            Err(_) => return false,
        };

        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };

        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let name = String::from_utf16_lossy(
                    &entry.szExeFile[..entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len())]
                );
                let name_lower = name.to_lowercase();
                for target in targets {
                    let target_lower = target.trim().to_lowercase();
                    if name_lower.contains(&target_lower) && !target_lower.is_empty() {
                        let _ = CloseHandle(snapshot);
                        return true;
                    }
                }

                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }
    false
}

#[cfg(not(windows))]
fn check_process_exists(targets: &[&str]) -> bool {
    // Basic fallback for non-windows platforms using pgrep
    for target in targets {
        let target = target.trim();
        if target.is_empty() { continue; }
        
        let success = std::process::Command::new("pgrep")
            .arg("-f")
            .arg(target)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
            
        if success {
            return true;
        }
    }
    false
}

fn check_condition(cond: &Condition) -> bool {
    let targets: Vec<&str> = cond.value.split(',').collect();
    
    match cond.ctype {
        ConditionType::Hostname => {
            let hostname = sysinfo::System::host_name().unwrap_or_else(|| "Unknown".to_string()).to_lowercase();
            for target in targets {
                let t = target.trim().to_lowercase();
                if !t.is_empty() && hostname.contains(&t) { return true; }
            }
            false
        }
        ConditionType::Username => {
            let username = std::env::var("USERNAME")
                .or_else(|_| std::env::var("USER"))
                .unwrap_or_else(|_| "Unknown".to_string()).to_lowercase();
            for target in targets {
                let t = target.trim().to_lowercase();
                if !t.is_empty() && username.contains(&t) { return true; }
            }
            false
        }
        ConditionType::Domain => {
            let domain = std::env::var("USERDOMAIN").unwrap_or_else(|_| "Unknown".to_string()).to_lowercase();
            for target in targets {
                let t = target.trim().to_lowercase();
                if !t.is_empty() && domain.contains(&t) { return true; }
            }
            false
        }
        ConditionType::ProcessName => {
            check_process_exists(&targets)
        }
        ConditionType::FilePath => {
            for target in targets {
                let t = target.trim();
                if !t.is_empty() && Path::new(t).exists() { return true; }
            }
            false
        }
        ConditionType::Country => {
            let country = crate::sys::get_fallback_country().to_lowercase();
            for target in targets {
                let t = target.trim().to_lowercase();
                if !t.is_empty() && country == t { return true; }
            }
            false
        }
    }
}

pub fn evaluate_conditions(conditions: &[Condition]) -> bool {
    let mut whitelist_groups: std::collections::HashMap<std::mem::Discriminant<ConditionType>, Vec<&Condition>> = std::collections::HashMap::new();

    // First evaluate blacklists (AND logic - none must match)
    for cond in conditions {
        if cond.action == ConditionAction::Blacklist {
            if check_condition(cond) {
                info!("Blacklist condition met for {:?} ({}), aborting execution.", cond.ctype, cond.value);
                return false;
            }
        } else if cond.action == ConditionAction::Whitelist {
            let discrim = std::mem::discriminant(&cond.ctype);
            whitelist_groups.entry(discrim).or_default().push(cond);
        }
    }

    // Then evaluate whitelists (OR logic within the same condition type)
    // E.g. If Hostname has 2 whitelists, only ONE needs to match.
    // But ALL condition types that have a whitelist must have at least one match.
    for (ctype, group) in whitelist_groups {
        let mut group_passed = false;
        for cond in &group {
            if check_condition(cond) {
                group_passed = true;
                break;
            }
        }
        
        if !group_passed {
            let type_str = format!("{:?}", group[0].ctype);
            info!("No whitelist condition met for {}, aborting execution.", type_str);
            return false;
        }
    }

    true
}
