use std::fs::OpenOptions;
use std::io::Write;

pub fn log_debug(msg: &str) {
    let log_path = "C:\\Users\\qwertyuiop\\source\\repos\\Cumster-master\\cumster_debug.log";
    match OpenOptions::new().create(true).append(true).open(log_path) {
        Ok(mut file) => {
            let elapsed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let _ = writeln!(file, "[{}] {}", elapsed, msg);
        }
        Err(e) => {
            eprintln!("FAILED TO OPEN LOG FILE: {:?}", e);
        }
    }
}
