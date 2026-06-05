#[derive(Clone, Copy, PartialEq)]
pub enum SortColumn {
    None,
    Hostname,
    Username,
    OsVersion,
    IpAddress,
    GeoLocation,
    Group,
    Version,
    Ping,
}

pub const ONLINE_THRESHOLD_SECS: i64 = 60;

/// Determines if a client is online based on its last_seen timestamp and sleep interval.
pub fn is_client_online(client: &shared::models::client::ClientInfo) -> bool {
    let Some(ref ts) = client.last_seen else { return false };
    let threshold = client.sleep_interval
        .map(|s| (s as i64 * 2).max(12))
        .unwrap_or(ONLINE_THRESHOLD_SECS);

    parse_last_seen_age_secs(ts)
        .map(|age| age < threshold)
        .unwrap_or(false)
}

/// Formats the last_seen timestamp into a human-readable relative string.
pub fn format_last_seen(last_seen: &Option<String>) -> String {
    let Some(ts) = last_seen else {
        return "Never".to_string();
    };
    match parse_last_seen_age_secs(ts) {
        Some(secs) if secs <= 10 => "Just now".to_string(),
        Some(secs) if secs < 60 => format!("{}s ago", secs),
        Some(secs) if secs < 3600 => format!("{}m ago", secs / 60),
        Some(secs) if secs < 86400 => format!("{}h ago", secs / 3600),
        Some(secs) => format!("{}d ago", secs / 86400),
        None => ts.clone(),
    }
}

/// Parses a SQLite CURRENT_TIMESTAMP string ("YYYY-MM-DD HH:MM:SS") and returns
/// the number of seconds since that timestamp. Returns None if parsing fails.
pub fn parse_last_seen_age_secs(ts: &str) -> Option<i64> {
    // SQLite CURRENT_TIMESTAMP format: "YYYY-MM-DD HH:MM:SS" (exactly 19 bytes)
    let (year, month, day, hour, min, sec) = if ts.len() >= 19
        && ts.as_bytes()[4] == b'-'
        && ts.as_bytes()[7] == b'-'
        && ts.as_bytes()[10] == b' '
        && ts.as_bytes()[13] == b':'
        && ts.as_bytes()[16] == b':'
    {
        let bytes = ts.as_bytes();
        let year: i32 = std::str::from_utf8(&bytes[0..4]).ok()?.parse().ok()?;
        let month: u32 = std::str::from_utf8(&bytes[5..7]).ok()?.parse().ok()?;
        let day: u32 = std::str::from_utf8(&bytes[8..10]).ok()?.parse().ok()?;
        let hour: u32 = std::str::from_utf8(&bytes[11..13]).ok()?.parse().ok()?;
        let min: u32 = std::str::from_utf8(&bytes[14..16]).ok()?.parse().ok()?;
        let sec: u32 = std::str::from_utf8(&bytes[17..19]).ok()?.parse().ok()?;
        (year, month, day, hour, min, sec)
    } else {
        // Fallback for non-standard formats
        let parts: Vec<&str> = ts.split(['-', ' ', ':']).collect();
        if parts.len() < 6 {
            return None;
        }
        let year: i32 = parts[0].parse().ok()?;
        let month: u32 = parts[1].parse().ok()?;
        let day: u32 = parts[2].parse().ok()?;
        let hour: u32 = parts[3].parse().ok()?;
        let min: u32 = parts[4].parse().ok()?;
        let sec: u32 = parts[5].parse().ok()?;
        (year, month, day, hour, min, sec)
    };

    // Convert to a rough Unix timestamp (good enough for age calculation)
    // Using a simplified calculation that handles common cases
    fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
        let y = y as i64 - if m <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = (y - era * 400) as u64;
        let m = m as u64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as u64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe as i64 - 719468
    }

    let last_seen_unix = days_from_civil(year, month, day) * 86400
        + hour as i64 * 3600
        + min as i64 * 60
        + sec as i64;

    let now_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;

    Some((now_unix - last_seen_unix).max(0))
}

/// Converts a 2-letter ISO country code into a regional flag emoji.
pub fn country_code_to_flag(code: &str) -> String {
    let code = code.to_uppercase();
    if code.len() != 2 {
        return "🏳️".to_string();
    }
    let mut flag = String::new();
    for ch in code.chars() {
        if let Some(c) = char::from_u32(0x1F1E6 + (ch as u32 - 'A' as u32)) {
            flag.push(c);
        }
    }
    flag
}

/// Converts a 2-letter country code to a 3-letter (Alpha-3) country code.
pub fn country_code_to_alpha3(code: &str) -> &'static str {
    match code.to_uppercase().as_str() {
        "AF" => "AFG", "AX" => "ALA", "AL" => "ALB", "DZ" => "DZA", "AS" => "ASM", "AD" => "AND",
        "AO" => "AGO", "AI" => "AIA", "AQ" => "ATA", "AG" => "ATG", "AR" => "ARG", "AM" => "ARM",
        "AW" => "ABW", "AU" => "AUS", "AT" => "AUT", "AZ" => "AZE", "BS" => "BHS", "BH" => "BHR",
        "BD" => "BGD", "BB" => "BRB", "BY" => "BLR", "BE" => "BEL", "BZ" => "BLZ", "BJ" => "BEN",
        "BM" => "BMU", "BT" => "BTN", "BO" => "BOL", "BQ" => "BES", "BA" => "BIH", "BW" => "BWA",
        "BV" => "BVT", "BR" => "BRA", "IO" => "IOT", "BN" => "BRN", "BG" => "BGR", "BF" => "BFA",
        "BI" => "BDI", "CV" => "CPV", "KH" => "KHM", "CM" => "CMR", "CA" => "CAN", "KY" => "CYM",
        "CF" => "CAF", "TD" => "TCD", "CL" => "CHL", "CN" => "CHN", "CX" => "CXR", "CC" => "CCK",
        "CO" => "COL", "KM" => "COM", "CD" => "COD", "CG" => "COG", "CK" => "COK", "CR" => "CRI",
        "CI" => "CIV", "HR" => "HRV", "CU" => "CUB", "CW" => "CUW", "CY" => "CYP", "CZ" => "CZE",
        "DK" => "DNK", "DJ" => "DJI", "DM" => "DMA", "DO" => "DOM", "EC" => "ECU", "EG" => "EGY",
        "SV" => "SLV", "GQ" => "GNQ", "ER" => "ERI", "EE" => "EST", "SZ" => "SWZ", "ET" => "ETH",
        "FK" => "FLK", "FO" => "FRO", "FJ" => "FJI", "FI" => "FIN", "FR" => "FRA", "GF" => "GUF",
        "PF" => "PYF", "TF" => "ATF", "GA" => "GAB", "GM" => "GMB", "GE" => "GEO", "DE" => "DEU",
        "GH" => "GHA", "GI" => "GIB", "GR" => "GRC", "GL" => "GRL", "GD" => "GRD", "GP" => "GLP",
        "GU" => "GUM", "GT" => "GTM", "GG" => "GGY", "GN" => "GIN", "GW" => "GNB", "GY" => "GUY",
        "HT" => "HTI", "HM" => "HMD", "VA" => "VAT", "HN" => "HND", "HK" => "HKG", "HU" => "HUN",
        "IS" => "ISL", "IN" => "IND", "ID" => "IDN", "IR" => "IRN", "IQ" => "IRQ", "IE" => "IRL",
        "IM" => "IMN", "IL" => "ISR", "IT" => "ITA", "JM" => "JAM", "JP" => "JPN", "JE" => "JEY",
        "JO" => "JOR", "KZ" => "KAZ", "KE" => "KEN", "KI" => "KIR", "KP" => "PRK", "KR" => "KOR",
        "KW" => "KWT", "KG" => "KGZ", "LA" => "LAO", "LV" => "LVA", "LB" => "LBN", "LS" => "LSO",
        "LR" => "LBR", "LY" => "LBY", "LI" => "LIE", "LT" => "LTU", "LU" => "LUX", "MO" => "MAC",
        "MG" => "MDG", "MW" => "MWI", "MY" => "MYS", "MV" => "MDV", "ML" => "MLI", "MT" => "MLT",
        "MH" => "MHL", "MQ" => "MTQ", "MR" => "MRT", "MU" => "MUS", "YT" => "MYT", "MX" => "MEX",
        "FM" => "FSM", "MD" => "MDA", "MC" => "MCO", "MN" => "MNG", "ME" => "MNE", "MS" => "MSR",
        "MA" => "MAR", "MZ" => "MOZ", "MM" => "MMR", "NA" => "NAM", "NR" => "NRU", "NP" => "NPL",
        "NL" => "NLD", "NC" => "NCL", "NZ" => "NZL", "NI" => "NIC", "NE" => "NER", "NG" => "NGA",
        "NU" => "NIU", "NF" => "NFK", "MP" => "MNP", "NO" => "NOR", "OM" => "OMN", "PK" => "PAK",
        "PW" => "PLW", "PS" => "PSE", "PA" => "PAN", "PG" => "PNG", "PY" => "PRY", "PE" => "PER",
        "PH" => "PHL", "PN" => "PCN", "PL" => "POL", "PT" => "PRT", "PR" => "PRI", "QA" => "QAT",
        "RE" => "REU", "RO" => "ROU", "RU" => "RUS", "RW" => "RWA", "BL" => "BLM", "SH" => "SHN",
        "KN" => "KNA", "LC" => "LCA", "MF" => "MAF", "PM" => "SPM", "VC" => "VCT", "WS" => "WSM",
        "SM" => "SMR", "ST" => "STP", "SA" => "SAU", "SN" => "SEN", "RS" => "SRB", "SC" => "SYC",
        "SL" => "SLE", "SG" => "SGP", "SX" => "SXM", "SK" => "SVK", "SI" => "SVN", "SB" => "SLB",
        "SO" => "SOM", "ZA" => "ZAF", "GS" => "SGS", "SS" => "SSD", "ES" => "ESP", "LK" => "LKA",
        "SD" => "SDN", "SR" => "SUR", "SJ" => "SJM", "SE" => "SWE", "CH" => "CHE", "SY" => "SYR",
        "TW" => "TWN", "TJ" => "TJK", "TZ" => "TZA", "TH" => "THA", "TL" => "TLS", "TG" => "TGO",
        "TK" => "TKL", "TO" => "TON", "TT" => "TTO", "TN" => "TUN", "TR" => "TUR", "TM" => "TKM",
        "TC" => "TCA", "TV" => "TUV", "UG" => "UGA", "UA" => "UKR", "AE" => "ARE", "GB" => "GBR",
        "UM" => "UMI", "US" => "USA", "UY" => "URY", "UZ" => "UZB", "VU" => "VUT", "VE" => "VEN",
        "VN" => "VNM", "VG" => "VGB", "VI" => "VIR", "WF" => "WLF", "EH" => "ESH", "YE" => "YEM",
        "ZM" => "ZMB", "ZW" => "ZWE",
        _ => "UNK",
    }
}
