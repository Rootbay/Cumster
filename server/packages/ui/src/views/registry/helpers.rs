use shared::models::registry::{RegistryHive, RegistryValueData};
use std::collections::{HashSet, HashMap};

pub fn get_full_display_path(hive: &RegistryHive, path: &str) -> String {
    let hive_str = match hive {
        RegistryHive::ClassesRoot => "HKEY_CLASSES_ROOT",
        RegistryHive::CurrentUser => "HKEY_CURRENT_USER",
        RegistryHive::LocalMachine => "HKEY_LOCAL_MACHINE",
        RegistryHive::Users => "HKEY_USERS",
        RegistryHive::CurrentConfig => "HKEY_CURRENT_CONFIG",
    };
    if path.is_empty() {
        format!("Computer\\{}", hive_str)
    } else {
        format!("Computer\\{}\\{}", hive_str, path)
    }
}

pub fn parse_display_path(input: &str) -> Option<(RegistryHive, String)> {
    let trimmed = input.trim_start_matches("Computer\\");
    let parts: Vec<&str> = trimmed.splitn(2, '\\').collect();
    if parts.is_empty() {
        return None;
    }
    let hive = match parts[0].to_uppercase().as_str() {
        "HKEY_CLASSES_ROOT" | "HKCR" => RegistryHive::ClassesRoot,
        "HKEY_CURRENT_USER" | "HKCU" => RegistryHive::CurrentUser,
        "HKEY_LOCAL_MACHINE" | "HKLM" => RegistryHive::LocalMachine,
        "HKEY_USERS" | "HKU" => RegistryHive::Users,
        "HKEY_CURRENT_CONFIG" | "HKCC" => RegistryHive::CurrentConfig,
        _ => return None,
    };
    let path = if parts.len() > 1 {
        parts[1].to_string()
    } else {
        String::new()
    };
    Some((hive, path))
}

#[allow(clippy::too_many_arguments)]
pub fn add_subkeys_recursive(
    hive: &RegistryHive,
    parent_path: &str,
    depth: usize,
    expanded_paths: &HashSet<(RegistryHive, String)>,
    cached_subkeys: &HashMap<(RegistryHive, String), Vec<String>>,
    selected_hive: &RegistryHive,
    current_path: &str,
    out: &mut Vec<(RegistryHive, String, String, usize, bool, bool)>,
) {
    if let Some(subkeys) = cached_subkeys.get(&(hive.clone(), parent_path.to_string())) {
        let mut sorted = subkeys.clone();
        sorted.sort_by_key(|a| a.to_lowercase());
        
        for subkey in sorted {
            let subkey_path = if parent_path.is_empty() {
                subkey.clone()
            } else {
                format!("{}\\{}", parent_path, subkey)
            };
            
            let is_expanded = expanded_paths.contains(&(hive.clone(), subkey_path.clone()));
            let is_selected = selected_hive == hive && current_path == subkey_path;
            
            out.push((
                hive.clone(),
                subkey_path.clone(),
                subkey.clone(),
                depth,
                is_expanded,
                is_selected,
            ));
            
            if is_expanded {
                add_subkeys_recursive(
                    hive,
                    &subkey_path,
                    depth + 1,
                    expanded_paths,
                    cached_subkeys,
                    selected_hive,
                    current_path,
                    out,
                );
            }
        }
    }
}

pub fn format_value_data(data: &RegistryValueData) -> String {
    match data {
        RegistryValueData::String(s) => s.clone(),
        RegistryValueData::ExpandString(s) => s.clone(),
        RegistryValueData::MultiString(list) => list.join(" | "),
        RegistryValueData::Dword(val) => format!("0x{:08X} ({})", val, val),
        RegistryValueData::Qword(val) => format!("0x{:016X} ({})", val, val),
        RegistryValueData::Binary(bytes) => {
            if bytes.is_empty() {
                "Zero-length binary value".to_string()
            } else {
                bytes.iter()
                    .take(16)
                    .map(|b| format!("{:02X}", b))
                    .collect::<Vec<String>>()
                    .join(" ")
                    + if bytes.len() > 16 { " ..." } else { "" }
            }
        }
        RegistryValueData::None => "—".to_string(),
    }
}
