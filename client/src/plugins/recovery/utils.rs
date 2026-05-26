use anyhow::Result;

#[cfg(windows)]
pub fn safe_copy_sqlite(src_path: &str, temp_path: &std::path::Path) -> Result<(), anyhow::Error> {
    use std::fs;
    let src = std::path::Path::new(src_path);

    // Copy main DB
    fs::copy(src, temp_path)?;

    let src_str = src.to_string_lossy();
    let temp_str = temp_path.to_string_lossy();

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
pub fn safe_cleanup_sqlite(temp_path: &std::path::Path) {
    use std::fs;
    let _ = fs::remove_file(temp_path);
    let temp_str = temp_path.to_string_lossy();
    let _ = fs::remove_file(format!("{}-wal", temp_str));
    let _ = fs::remove_file(format!("{}-shm", temp_str));
}

#[cfg(windows)]
pub struct SqliteTempCopy {
    temp_path: std::path::PathBuf,
}

#[cfg(windows)]
impl SqliteTempCopy {
    pub fn new(src_path: &str, temp_path: std::path::PathBuf) -> Result<Self, anyhow::Error> {
        safe_copy_sqlite(src_path, &temp_path)?;
        Ok(Self { temp_path })
    }

    pub fn path(&self) -> &std::path::Path {
        &self.temp_path
    }
}

#[cfg(windows)]
impl Drop for SqliteTempCopy {
    fn drop(&mut self) {
        safe_cleanup_sqlite(&self.temp_path);
    }
}

