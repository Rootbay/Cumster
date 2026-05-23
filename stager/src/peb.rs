//! Custom PEB-walking module for resolving API addresses without `GetProcAddress`.
//! Heavily relies on undocumented Windows structures. Assumes x86_64 architecture.

use std::arch::asm;
use std::ffi::c_void;

/// Simple DJB2 hash algorithm for obfuscating strings.
pub const fn djb2_hash(string: &[u8]) -> u32 {
    let mut hash = 5381u32;
    let mut i = 0;
    while i < string.len() {
        hash = hash.wrapping_mul(33).wrapping_add(string[i] as u32);
        i += 1;
    }
    hash
}

/// Case-insensitive wide-string djb2 hash (for module names)
pub const fn djb2_hash_wide_case_insensitive(string: &[u16]) -> u32 {
    let mut hash = 5381u32;
    let mut i = 0;
    while i < string.len() {
        let mut c = string[i];
        if c == 0 {
            break; // Stop at the null terminator
        }
        if c >= b'A' as u16 && c <= b'Z' as u16 {
            c += 32; // to lowercase
        }
        hash = hash.wrapping_mul(33).wrapping_add(c as u32);
        i += 1;
    }
    hash
}

/// Resolves the base address of a loaded module by the djb2 hash of its wide name.
#[cfg(target_arch = "x86_64")]
pub unsafe fn get_module_handle(module_hash: u32) -> *mut c_void {
    unsafe {
        let peb: u64;
        asm!(
            "mov {}, gs:[0x60]",
            out(reg) peb,
            options(pure, nomem, nostack)
        );

        let ldr = *(peb as *const u64).add(0x18 / 8);
        let mut entry = *(ldr as *const u64).add(0x10 / 8); // InLoadOrderModuleList

        while entry != ldr.wrapping_add(0x10) {
            let base_address = *(entry as *const u64).add(0x30 / 8);
            
            let buffer_addr = *(entry as *const u64).add(0x60 / 8) as *const u16;
            let length = *(entry as *const u16).add(0x58 / 2) as usize / 2; // length in wide chars
            
            if buffer_addr.is_null() || length == 0 {
                entry = *(entry as *const u64); // next Flink
                continue;
            }
            
            let slice = std::slice::from_raw_parts(buffer_addr, length);
            if djb2_hash_wide_case_insensitive(slice) == module_hash {
                return base_address as *mut c_void;
            }

            entry = *(entry as *const u64); // next Flink
        }

        std::ptr::null_mut()
    }
}

/// Resolves the address of an exported function by its djb2 hash.
#[cfg(target_arch = "x86_64")]
pub unsafe fn get_proc_address(module: *mut c_void, func_hash: u32) -> *mut c_void {
    unsafe {
        if module.is_null() {
            return std::ptr::null_mut();
        }

        let base = module as *const u8;
        
        let e_magic = *(base as *const u16);
        if e_magic != 0x5A4D { // "MZ"
            return std::ptr::null_mut();
        }

        let e_lfanew = *(base.add(0x3C) as *const u32);
        let nt_headers = base.add(e_lfanew as usize);
        
        let signature = *(nt_headers as *const u32);
        if signature != 0x00004550 { // "PE\0\0"
            return std::ptr::null_mut();
        }

        // PE32+ (x64) Export Directory is at offset 0x88 from NT headers
        let export_dir_rva = *(nt_headers.add(0x88) as *const u32);
        let export_dir_size = *(nt_headers.add(0x8C) as *const u32);
        if export_dir_rva == 0 {
            return std::ptr::null_mut();
        }

        let export_dir = base.add(export_dir_rva as usize);
        
        let number_of_names = *(export_dir.add(0x18) as *const u32);
        let addr_of_funcs = base.add(*(export_dir.add(0x1C) as *const u32) as usize) as *const u32;
        let addr_of_names = base.add(*(export_dir.add(0x20) as *const u32) as usize) as *const u32;
        let addr_of_ords = base.add(*(export_dir.add(0x24) as *const u32) as usize) as *const u16;

        for i in 0..number_of_names {
            let name_rva = *addr_of_names.add(i as usize);
            let name_ptr = base.add(name_rva as usize);
            
            // Find null terminator for string length
            let mut len = 0;
            while *name_ptr.add(len) != 0 {
                len += 1;
            }
            
            let slice = std::slice::from_raw_parts(name_ptr, len);
            if djb2_hash(slice) == func_hash {
                let ordinal = *addr_of_ords.add(i as usize);
                let func_rva = *addr_of_funcs.add(ordinal as usize);
                
                // Check if the function is forwarded (RVA points inside the export directory)
                if func_rva >= export_dir_rva && func_rva < export_dir_rva + export_dir_size {
                    return std::ptr::null_mut();
                }

                return base.add(func_rva as usize) as *mut c_void;
            }
        }

        std::ptr::null_mut()
    }
}
