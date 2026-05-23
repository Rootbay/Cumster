use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN};
use windows::Win32::Foundation::{HLOCAL, LocalFree};

fn main() {
    let _ = CRYPT_INTEGER_BLOB::default();
    let _ = CRYPTPROTECT_UI_FORBIDDEN;
    let _ = LocalFree;
}
