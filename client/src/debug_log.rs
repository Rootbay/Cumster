use std::fs::OpenOptions;
use std::io::Write;

pub fn log_debug(msg: &str) {
    let log_path = "c:\\Users\\qwertyuiop\\source\\repos\\Cumster-master\\cumster_debug.log";
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_path) {
        let elapsed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let _ = writeln!(file, "[{}] {}", elapsed, msg);
    }
}
