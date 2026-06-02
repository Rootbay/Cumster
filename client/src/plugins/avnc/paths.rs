#[cfg(windows)]
pub fn expand_env_vars(path: &str) -> String {
    let mut result = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            let mut var_name = String::new();
            let mut found_closing = false;
            while let Some(&next_c) = chars.peek() {
                if next_c == '%' {
                    chars.next();
                    found_closing = true;
                    break;
                } else if next_c == '\\' || next_c == '/' {
                    break;
                } else {
                    var_name.push(chars.next().unwrap_or('?'));
                }
            }
            if found_closing && !var_name.is_empty() {
                if let Ok(val) = std::env::var(&var_name) {
                    result.push_str(&val);
                } else {
                    result.push('%');
                    result.push_str(&var_name);
                    result.push('%');
                }
            } else {
                result.push('%');
                result.push_str(&var_name);
            }
        } else {
            result.push(c);
        }
    }
    result
}

#[cfg(windows)]
pub fn parse_command_line(cmdline: &str) -> (String, Vec<String>) {
    let cmdline = cmdline.trim();
    if cmdline.is_empty() {
        return (String::new(), Vec::new());
    }

    use windows::Win32::UI::Shell::CommandLineToArgvW;
    use windows::Win32::Foundation::LocalFree;
    use windows::core::PCWSTR;
    use std::os::windows::ffi::OsStringExt;
    use std::ffi::OsString;

    let mut argc = 0;
    let mut args = Vec::new();
    let program;

    let mut cmdline_utf16: Vec<u16> = cmdline.encode_utf16().collect();
    cmdline_utf16.push(0);

    unsafe {
        let argv = CommandLineToArgvW(PCWSTR(cmdline_utf16.as_ptr()), &mut argc);
        if !argv.is_null() && argc > 0 {
            let argv_slice = std::slice::from_raw_parts(argv, argc as usize);
            let mut raw_args = Vec::new();
            for i in 0..argc {
                let arg_ptr = argv_slice[i as usize];
                if !arg_ptr.is_null() {
                    let mut len = 0;
                    while *arg_ptr.0.add(len) != 0 { len += 1; }
                    let slice = std::slice::from_raw_parts(arg_ptr.0, len);
                    let arg_str = OsString::from_wide(slice).to_string_lossy().into_owned();
                    raw_args.push(arg_str);
                }
            }
            let _ = LocalFree(windows::Win32::Foundation::HLOCAL(argv as _));

            if raw_args.is_empty() {
                program = cmdline.to_string();
            } else {
                let mut path_candidate = raw_args[0].clone();
                let mut found_idx = 0;
                
                if !cmdline.starts_with('"') && !std::path::Path::new(&path_candidate).exists() {
                    let mut best_file_idx = None;
                    let mut best_dir_idx = None;
                    let mut current_build = raw_args[0].clone();
                    for i in 1..raw_args.len() {
                        current_build = format!("{} {}", current_build, raw_args[i]);
                        let path = std::path::Path::new(&current_build);
                        if path.is_file() {
                            best_file_idx = Some((current_build.clone(), i));
                        } else if path.exists() {
                            best_dir_idx = Some((current_build.clone(), i));
                        }
                    }
                    if let Some((path, idx)) = best_file_idx.or(best_dir_idx) {
                        path_candidate = path;
                        found_idx = idx;
                    }
                }
                
                program = path_candidate;
                for i in (found_idx + 1)..raw_args.len() {
                    args.push(raw_args[i].clone());
                }
            }
        } else {
            program = cmdline.to_string();
        }
    }
    (program, args)
}

pub fn find_latest_discord_exe() -> Option<String> {
    let local_appdata = std::env::var(obf_macro::obf!("LOCALAPPDATA").as_str()).ok()?;
    let discord_dir = std::path::Path::new(&local_appdata).join(obf_macro::obf!("Discord").as_str());
    if !discord_dir.exists() {
        return None;
    }

    let mut latest_ver: Option<Vec<u32>> = None;
    let mut latest_path = None;

    if let Ok(entries) = std::fs::read_dir(discord_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir()
                && let Some(name) = path.file_name().and_then(|n| n.to_str())
                    && let Some(ver_str) = name.strip_prefix("app-") {
                        let ver_parts: Vec<u32> = ver_str
                            .split('.')
                            .map(|s| s.parse::<u32>().unwrap_or(0))
                            .collect();
                        if latest_ver.as_ref().map_or(true, |lv| ver_parts > *lv) {
                            let exe_path = path.join(obf_macro::obf!("Discord.exe").as_str());
                            if exe_path.exists() {
                                latest_ver = Some(ver_parts);
                                latest_path = Some(exe_path.to_string_lossy().to_string());
                            }
                        }
                    }
        }
    }
    latest_path
}

#[cfg(windows)]
pub fn find_browser_in_registry(exe_name: &str) -> Option<String> {
    use winreg::{RegKey, enums::{HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER, KEY_READ}};
    
    let path = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{}", exe_name);
    
    // 1. Try HKEY_CURRENT_USER first (user-local installation)
    if let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(&path, KEY_READ)
        && let Ok(val) = hkcu.get_value::<String, _>("") {
            let cleaned = val.trim_matches('"').to_string();
            if std::path::Path::new(&cleaned).exists() {
                return Some(cleaned);
            }
        }
    
    // 2. Try HKEY_LOCAL_MACHINE next (system-wide installation)
    if let Ok(hklm) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(&path, KEY_READ)
        && let Ok(val) = hklm.get_value::<String, _>("") {
            let cleaned = val.trim_matches('"').to_string();
            if std::path::Path::new(&cleaned).exists() {
                return Some(cleaned);
            }
        }
    
    None
}

#[cfg(windows)]
pub fn resolve_browser_path(program: &str) -> String {
    let prog_lower = program.to_lowercase();
    
    // If the path already exists directly, return it
    if std::path::Path::new(program).exists() {
        return program.to_string();
    }
    
    let prog_clean = program.trim_matches('"');
    if std::path::Path::new(prog_clean).exists() {
        return prog_clean.to_string();
    }
    
    let (exe_name, common_paths) = if prog_lower.contains("chrome") {
        let local_appdata = std::env::var(obf_macro::obf!("LOCALAPPDATA").as_str()).unwrap_or_default();
        let program_files = std::env::var(obf_macro::obf!("ProgramFiles").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files").as_str().to_string());
        let program_files_x86 = std::env::var(obf_macro::obf!("ProgramFiles(x86)").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files (x86)").as_str().to_string());
        (
            obf_macro::obf!("chrome.exe").as_str().to_string(),
            vec![
                format!(r"{}\Google\Chrome\Application\chrome.exe", program_files),
                format!(r"{}\Google\Chrome\Application\chrome.exe", program_files_x86),
                format!(r"{}\Google\Chrome\Application\chrome.exe", local_appdata),
            ]
        )
    } else if prog_lower.contains("msedge") || prog_lower.contains("edge") {
        let program_files = std::env::var(obf_macro::obf!("ProgramFiles").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files").as_str().to_string());
        let program_files_x86 = std::env::var(obf_macro::obf!("ProgramFiles(x86)").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files (x86)").as_str().to_string());
        (
            obf_macro::obf!("msedge.exe").as_str().to_string(),
            vec![
                format!(r"{}\Microsoft\Edge\Application\msedge.exe", program_files_x86),
                format!(r"{}\Microsoft\Edge\Application\msedge.exe", program_files),
            ]
        )
    } else if prog_lower.contains("brave") {
        let local_appdata = std::env::var(obf_macro::obf!("LOCALAPPDATA").as_str()).unwrap_or_default();
        let program_files = std::env::var(obf_macro::obf!("ProgramFiles").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files").as_str().to_string());
        (
            obf_macro::obf!("brave.exe").as_str().to_string(),
            vec![
                format!(r"{}\BraveSoftware\Brave-Browser\Application\brave.exe", program_files),
                format!(r"{}\BraveSoftware\Brave-Browser\Application\brave.exe", local_appdata),
            ]
        )
    } else if prog_lower.contains("firefox") {
        let program_files = std::env::var(obf_macro::obf!("ProgramFiles").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files").as_str().to_string());
        let program_files_x86 = std::env::var(obf_macro::obf!("ProgramFiles(x86)").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files (x86)").as_str().to_string());
        (
            obf_macro::obf!("firefox.exe").as_str().to_string(),
            vec![
                format!(r"{}\Mozilla Firefox\firefox.exe", program_files),
                format!(r"{}\Mozilla Firefox\firefox.exe", program_files_x86),
            ]
        )
    } else if prog_lower.contains("opera") {
        let local_appdata = std::env::var(obf_macro::obf!("LOCALAPPDATA").as_str()).unwrap_or_default();
        let program_files = std::env::var(obf_macro::obf!("ProgramFiles").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files").as_str().to_string());
        let program_files_x86 = std::env::var(obf_macro::obf!("ProgramFiles(x86)").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files (x86)").as_str().to_string());
        (
            obf_macro::obf!("opera.exe").as_str().to_string(),
            vec![
                format!(r"{}\Programs\Opera\opera.exe", local_appdata),
                format!(r"{}\Opera\opera.exe", program_files),
                format!(r"{}\Opera\opera.exe", program_files_x86),
            ]
        )
    } else if prog_lower.contains("vivaldi") {
        let local_appdata = std::env::var(obf_macro::obf!("LOCALAPPDATA").as_str()).unwrap_or_default();
        let program_files = std::env::var(obf_macro::obf!("ProgramFiles").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files").as_str().to_string());
        (
            obf_macro::obf!("vivaldi.exe").as_str().to_string(),
            vec![
                format!(r"{}\Vivaldi\Application\vivaldi.exe", local_appdata),
                format!(r"{}\Vivaldi\Application\vivaldi.exe", program_files),
            ]
        )
    } else if prog_lower.contains("yandex") {
        let local_appdata = std::env::var(obf_macro::obf!("LOCALAPPDATA").as_str()).unwrap_or_default();
        let program_files = std::env::var(obf_macro::obf!("ProgramFiles").as_str()).unwrap_or_else(|_| obf_macro::obf!("C:\\Program Files").as_str().to_string());
        (
            obf_macro::obf!("browser.exe").as_str().to_string(),
            vec![
                format!(r"{}\Yandex\YandexBrowser\Application\browser.exe", local_appdata),
                format!(r"{}\Yandex\YandexBrowser\Application\browser.exe", program_files),
            ]
        )
    } else {
        return program.to_string();
    };
    
    // 1. Try registry lookup
    if let Some(reg_path) = find_browser_in_registry(&exe_name) {
        tracing::info!("aVNC Registry Lookup: Resolved '{}' via App Paths to '{}'", program, reg_path);
        return reg_path;
    }
    
    // 2. Try common installation paths
    for path in common_paths {
        if std::path::Path::new(&path).exists() {
            tracing::info!("aVNC Registry Lookup: Resolved '{}' via well-known path to '{}'", program, path);
            return path;
        }
    }
    
    program.to_string()
}

pub fn cleanup_old_profiles() {
    if let Ok(local_appdata) = std::env::var(obf_macro::obf!("LOCALAPPDATA").as_str()) {
        let temp_path = std::path::PathBuf::from(local_appdata).join(obf_macro::obf!("Temp").as_str());
        if let Ok(entries) = std::fs::read_dir(temp_path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir()
                    && let Some(name) = p.file_name().and_then(|n| n.to_str())
                        && name.starts_with("~DF") && name.ends_with(".tmp") {
                            let _ = std::fs::remove_dir_all(&p);
                        }
            }
        }
    }
}
