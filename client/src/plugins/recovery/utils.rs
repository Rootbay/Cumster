use anyhow::Result;

#[cfg(windows)]
pub fn safe_copy_sqlite(src_path: &str, temp_path: &str) -> Result<(), anyhow::Error> {
    use std::fs;
    let src = std::path::Path::new(src_path);
    let temp = std::path::Path::new(temp_path);

    // Copy main DB
    fs::copy(src, temp)?;

    let src_str = src.to_string_lossy();
    let temp_str = temp.to_string_lossy();

    let wal_src = format!("{}-wal", src_str);
    let wal_temp = format!("{}-wal", temp_str);
    if std::path::Path::new(&wal_src).exists() {
        let _ = fs::copy(&wal_src, &wal_temp);
    }

    let shm_src = format!("{}-shm", src_str);
    let shm_temp = format!("{}-shm", temp_str);
    if std::path::Path::new(&shm_src).exists() {
        let _ = fs::copy(&shm_src, &shm_temp);
    }

    Ok(())
}

#[cfg(windows)]
pub fn safe_cleanup_sqlite(temp_path: &str) {
    use std::fs;
    let _ = fs::remove_file(temp_path);
    let _ = fs::remove_file(format!("{}-wal", temp_path));
    let _ = fs::remove_file(format!("{}-shm", temp_path));
}
