#![allow(unsafe_code)]

use std::ffi::c_void;
use std::time::Duration;

#[cfg(windows)]
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, BOOLEAN},
    System::{
        Diagnostics::Debug::CONTEXT,
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
        },
        LibraryLoader::{GetModuleHandleA, GetProcAddress, LoadLibraryA},
        Threading::{
            CreateEventW, CreateTimerQueue, WaitForSingleObject,
            OpenThread, SuspendThread, ResumeThread, THREAD_SUSPEND_RESUME, 
            GetCurrentProcessId, GetCurrentThreadId,
        },
    },
};

#[cfg(windows)]
#[repr(C)]
struct UString {
    length: u32,
    maximum_length: u32,
    buffer: *mut c_void,
}

#[cfg(windows)]
type RtlCaptureContextFn = unsafe extern "system" fn(*mut CONTEXT);

#[cfg(windows)]
pub fn obfuscated_sleep(duration: Duration) {
    let sleep_time_ms = duration.as_millis() as u32;

    unsafe {
        let ntdll = LoadLibraryA(windows::core::s!("ntdll.dll")).unwrap();
        let advapi32 = LoadLibraryA(windows::core::s!("advapi32.dll")).unwrap();
        let kernel32 = GetModuleHandleA(windows::core::s!("kernel32.dll")).unwrap();
        
        let _rtl_capture_context_addr = GetProcAddress(kernel32, windows::core::s!("RtlCaptureContext")).unwrap();
        let _virtual_protect_addr = GetProcAddress(kernel32, windows::core::s!("VirtualProtect")).unwrap();
        let set_event_addr = GetProcAddress(kernel32, windows::core::s!("SetEvent")).unwrap();
        let wait_for_single_object_addr = GetProcAddress(kernel32, windows::core::s!("WaitForSingleObject")).unwrap();
        
        let _system_function_032_addr = GetProcAddress(advapi32, windows::core::s!("SystemFunction032")).unwrap();
        let nt_continue_addr = GetProcAddress(ntdll, windows::core::s!("NtContinue")).unwrap();
        let rtl_exit_user_thread_addr = GetProcAddress(ntdll, windows::core::s!("RtlExitUserThread")).unwrap();

        let mut suspended_threads: Vec<HANDLE> = Vec::new();
        let current_pid = GetCurrentProcessId();
        let current_tid = GetCurrentThreadId();

        if let Ok(h_snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) {
            let mut te32 = THREADENTRY32::default();
            te32.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;

            if Thread32First(h_snapshot, &mut te32).is_ok() {
                loop {
                    if te32.th32OwnerProcessID == current_pid && te32.th32ThreadID != current_tid {
                        if let Ok(h_thread) = OpenThread(THREAD_SUSPEND_RESUME, false, te32.th32ThreadID) {
                            SuspendThread(h_thread);
                            suspended_threads.push(h_thread);
                        }
                    }
                    if Thread32Next(h_snapshot, &mut te32).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(h_snapshot);
        }

        // Use MANUAL RESET event (true) so ALL threads wake up when signaled
        let h_event = CreateEventW(None, true, false, None).unwrap();
        let h_timer_queue = CreateTimerQueue().unwrap();


        
        let image_base = GetModuleHandleA(windows::core::PCSTR::null()).unwrap().0 as *mut u8;
        let dos_header = &*(image_base as *const windows::Win32::System::SystemServices::IMAGE_DOS_HEADER);
        let nt_headers = &*(image_base.offset(dos_header.e_lfanew as isize) as *const windows::Win32::System::Diagnostics::Debug::IMAGE_NT_HEADERS64);
        let image_size = nt_headers.OptionalHeader.SizeOfImage;

        let optional_header_offset = 24; // Signature (4) + FileHeader (20)
        let section_header_ptr = (nt_headers as *const _ as *const u8)
            .add(optional_header_offset)
            .add(nt_headers.FileHeader.SizeOfOptionalHeader as usize) as *const windows::Win32::System::Diagnostics::Debug::IMAGE_SECTION_HEADER;
            
        let mut text_rva: u32 = 0;
        let mut text_size: u32 = 0;
        
        let obfuscated_sleep_addr = obfuscated_sleep as *const () as usize;
        let image_base_usize = image_base as usize;
        let target_rva = (obfuscated_sleep_addr - image_base_usize) as u32;
        
        for i in 0..nt_headers.FileHeader.NumberOfSections {
            let section = &*section_header_ptr.offset(i as isize);
            let start = section.VirtualAddress;
            let end = start + section.Misc.VirtualSize;
            
            if target_rva >= start && target_rva < end {
                text_rva = section.VirtualAddress;
                text_size = section.Misc.VirtualSize;
                break;
            }
        }
        
        if text_size == 0 {
            // Fallback if not found (should never happen)
            text_rva = 0x1000;
            text_size = image_size - 0x1000;
        }

        let _key = b"Secr3tK3y123";
        
        // We need an event to wait on
        // ---------------------------------------------------------
        // Build the ROP Chains in the Context Structures
        struct ObfVars {
            contexts: [CONTEXT; 3],
            sleep_time_ms: u32,
            h_event: HANDLE,
            wait_for_single_object_addr: u64,
            set_event_addr: u64,
            rtl_exit_user_thread_addr: u64,
            nt_continue_addr: u64,
            trampoline_base: u64,
            restored: bool,
        }
        
        static mut OBF_VARS: *mut ObfVars = std::ptr::null_mut();
        
        if OBF_VARS.is_null() {
            let layout = std::alloc::Layout::new::<ObfVars>();
            OBF_VARS = std::alloc::alloc_zeroed(layout) as *mut ObfVars;
        }
        
        let obf_vars = &mut *OBF_VARS;
        
        obf_vars.sleep_time_ms = sleep_time_ms;
        obf_vars.h_event = h_event;
        obf_vars.wait_for_single_object_addr = wait_for_single_object_addr as u64;
        obf_vars.set_event_addr = set_event_addr as u64;
        obf_vars.rtl_exit_user_thread_addr = rtl_exit_user_thread_addr as u64;
        obf_vars.nt_continue_addr = nt_continue_addr as u64;

        static mut SHELLCODE_ADDR: *mut c_void = std::ptr::null_mut();
        
        if SHELLCODE_ADDR.is_null() {
            SHELLCODE_ADDR = windows::Win32::System::Memory::VirtualAlloc(
                None,
                0x1000,
                windows::Win32::System::Memory::MEM_COMMIT | windows::Win32::System::Memory::MEM_RESERVE,
                windows::Win32::System::Memory::PAGE_EXECUTE_READWRITE,
            );
        }

        obf_vars.trampoline_base = SHELLCODE_ADDR as u64;

        // Build 2 trampolines to perfectly sequence the ROP chain
        let mut shellcode: Vec<u8> = vec![];
        for i in 1..=2 {
            // mov rcx, &contexts[i]
            shellcode.extend_from_slice(&[0x48, 0xB9]);
            let context_ptr = &mut obf_vars.contexts[i] as *mut _ as u64;
            shellcode.extend_from_slice(&context_ptr.to_le_bytes());

            // mov rdx, 0 (TestAlert = FALSE)
            shellcode.extend_from_slice(&[0x48, 0x31, 0xD2, 0x90, 0x90, 0x90, 0x90]); // 7 bytes to match previous length

            // mov rax, nt_continue_addr
            shellcode.extend_from_slice(&[0x48, 0xB8]);
            shellcode.extend_from_slice(&(nt_continue_addr as u64).to_le_bytes());

            // jmp rax
            shellcode.extend_from_slice(&[0xFF, 0xE0]);
        }

        std::ptr::copy_nonoverlapping(shellcode.as_ptr(), SHELLCODE_ADDR as *mut u8, shellcode.len());

        unsafe extern "system" fn timer_callback(param: *mut c_void, _timer_or_wait_fired: BOOLEAN) {
            unsafe {
            let obf_vars = &mut *(param as *mut ObfVars);

            // Capture the context of the current thread
            let rtl_capture_context: unsafe extern "system" fn(*mut CONTEXT) = std::mem::transmute(
                windows::Win32::System::LibraryLoader::GetProcAddress(
                    windows::Win32::System::LibraryLoader::GetModuleHandleA(windows::core::s!("ntdll.dll")).unwrap(),
                    windows::core::s!("RtlCaptureContext")
                ).unwrap()
            );
            
            let mut original_context = std::mem::zeroed::<CONTEXT>();
            rtl_capture_context(&mut original_context);
            
            if obf_vars.restored {
                obf_vars.restored = false;
                return;
            }
            obf_vars.restored = true;
            
            obf_vars.contexts[0] = original_context.clone();
            obf_vars.contexts[0].ContextFlags = windows::Win32::System::Diagnostics::Debug::CONTEXT_FLAGS(0x10000b);

            let base_rsp = obf_vars.contexts[0].Rsp;
            let trampoline_base = obf_vars.trampoline_base;

            // Context 0: WaitForSingleObject (Sleep)
            let mut safe_rsp = base_rsp - 0x100;
            safe_rsp &= !0xF; // 16-byte align
            let caller_rsp = safe_rsp - 0x20; // 32 bytes shadow space
            let final_rsp = caller_rsp - 0x8; // Simulate CALL pushing return address
            
            obf_vars.contexts[0].Rsp = final_rsp;
            *(obf_vars.contexts[0].Rsp as *mut u64) = trampoline_base; // Returns to Trampoline 1
            
            obf_vars.contexts[0].Rip = obf_vars.wait_for_single_object_addr;
            obf_vars.contexts[0].Rcx = 0xFFFFFFFFFFFFFFFF; // GetCurrentProcess()
            obf_vars.contexts[0].Rdx = obf_vars.sleep_time_ms as u64;

            // Context 1: SetEvent
            obf_vars.contexts[1] = obf_vars.contexts[0].clone();
            let mut safe_rsp = base_rsp - 0x200;
            safe_rsp &= !0xF;
            let caller_rsp = safe_rsp - 0x20;
            let final_rsp = caller_rsp - 0x8;
            obf_vars.contexts[1].Rsp = final_rsp;
            *(obf_vars.contexts[1].Rsp as *mut u64) = trampoline_base + 29; // Returns to Trampoline 2
            
            obf_vars.contexts[1].Rip = obf_vars.set_event_addr;
            obf_vars.contexts[1].Rcx = obf_vars.h_event.0 as u64;

            // Context 2: Cleanly restore original thread pool worker context
            obf_vars.contexts[2] = original_context.clone();
            
            // Kick off the ROP chain!
            let nt_continue: unsafe extern "system" fn(*mut CONTEXT, BOOLEAN) = std::mem::transmute(obf_vars.nt_continue_addr);
            nt_continue(&mut obf_vars.contexts[0], BOOLEAN(0));
            }
        }
        
        let flags = windows::Win32::System::Threading::WORKER_THREAD_FLAGS(0); // Standard worker thread
        
        let mut timer_handle = HANDLE(0);
        windows::Win32::System::Threading::CreateTimerQueueTimer(&mut timer_handle, h_timer_queue, Some(timer_callback), Some(OBF_VARS as *const c_void), 100, 0, flags).unwrap();
        
        WaitForSingleObject(h_event, windows::Win32::System::Threading::INFINITE);
        
        // Let the worker threads finish terminating before our local variables are freed
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        let _ = CloseHandle(h_event);
        let _ = windows::Win32::System::Threading::DeleteTimerQueueEx(h_timer_queue, HANDLE(0));

        for h_thread in suspended_threads {
            ResumeThread(h_thread);
            let _ = CloseHandle(h_thread);
        }
    }
}

#[cfg(not(windows))]
pub fn obfuscated_sleep(duration: Duration) {
    std::thread::sleep(duration);
}
