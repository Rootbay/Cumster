// ─── Input Validation Helper Functions ───

pub fn validate_ip_or_domain(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return Some("IP or Domain cannot be empty");
    }
    if trimmed.parse::<std::net::IpAddr>().is_ok() {
        return None;
    }
    if trimmed == "localhost" {
        return None;
    }
    if trimmed.len() < 3 {
        return Some("Domain name is too short");
    }
    let has_valid_chars = trimmed.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '-');
    if !has_valid_chars {
        return Some("Domain contains invalid characters");
    }
    if !trimmed.contains('.') || trimmed.starts_with('.') || trimmed.ends_with('.') || trimmed.contains("..") {
        return Some("Must be a valid IP address or domain name");
    }
    None
}

pub fn validate_optional_ip_or_domain(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.parse::<std::net::IpAddr>().is_ok() {
        return None;
    }
    if trimmed == "localhost" {
        return None;
    }
    if trimmed.len() < 3 {
        return Some("Domain name is too short");
    }
    let has_valid_chars = trimmed.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '-');
    if !has_valid_chars {
        return Some("Domain contains invalid characters");
    }
    if !trimmed.contains('.') || trimmed.starts_with('.') || trimmed.ends_with('.') || trimmed.contains("..") {
        return Some("Must be a valid IP address or domain name");
    }
    None
}

pub fn validate_port(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return Some("Port cannot be empty");
    }
    match trimmed.parse::<u16>() {
        Ok(port) if port > 0 => None,
        _ => Some("Must be a valid port number (1-65535)"),
    }
}

pub fn validate_optional_port(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.parse::<u16>() {
        Ok(port) if port > 0 => None,
        _ => Some("Must be a valid port number (1-65535)"),
    }
}

pub fn validate_sni(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return Some("SNI cannot be empty");
    }
    if trimmed == "localhost" {
        return None;
    }
    let has_valid_chars = trimmed.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '-');
    if !has_valid_chars || !trimmed.contains('.') || trimmed.starts_with('.') || trimmed.ends_with('.') || trimmed.contains("..") {
        return Some("Must be a valid domain name");
    }
    None
}

pub fn validate_sleep(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return Some("Sleep interval cannot be empty");
    }
    match trimmed.parse::<u32>() {
        Ok(sleep) if sleep > 0 => None,
        _ => Some("Must be a positive integer"),
    }
}

pub fn validate_jitter(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return Some("Jitter cannot be empty");
    }
    match trimmed.parse::<u32>() {
        Ok(jitter) if jitter <= 100 => None,
        _ => Some("Must be between 0 and 100"),
    }
}

pub fn validate_pe_version(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return Some("Version cannot be empty");
    }
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() != 4 {
        return Some("Must be in format X.X.X.X (e.g. 10.0.0.0)");
    }
    for part in parts {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return Some("Each version component must be a number");
        }
        if part.parse::<u16>().is_err() {
            return Some("Each block must be 0-65535");
        }
    }
    None
}

pub fn validate_pe_icon(v: &str) -> Option<&'static str> {
    let trimmed = v.trim();
    if trimmed.is_empty() {
        return None;
    }
    if !trimmed.to_lowercase().ends_with(".ico") {
        return Some("Path must end with .ico");
    }
    None
}

pub fn validate_stager_url(v: &str, required: bool) -> Option<&'static str> {
    let trimmed = v.trim();
    if !required {
        return None;
    }
    if trimmed.is_empty() {
        return Some("Stager URL is required");
    }
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return Some("Must start with http:// or https://");
    }
    None
}

pub fn validate_payload_key(v: &str, required: bool) -> Option<&'static str> {
    let trimmed = v.trim();
    if !required {
        return None;
    }
    if trimmed.is_empty() {
        return Some("Key is required");
    }
    if trimmed.len() != 32 {
        return Some("Key must be exactly 32 characters");
    }
    None
}

pub fn validate_hollow_target(v: &str, required: bool) -> Option<&'static str> {
    let trimmed = v.trim();
    if !required {
        return None;
    }
    if trimmed.is_empty() {
        return Some("Hollow target path is required");
    }
    if !trimmed.to_lowercase().ends_with(".exe") {
        return Some("Must end with .exe");
    }
    None
}
