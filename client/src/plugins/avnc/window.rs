use std::collections::{HashSet, HashMap, VecDeque};
use std::ffi::c_void;
use super::syscalls;

#[cfg(windows)]
pub fn build_descendant_set(target_pid: u32) -> HashSet<u32> {
    let mut valid_pids = HashSet::new();
    valid_pids.insert(target_pid);
    
    type NTSTATUS = i32;
    type SYSTEM_INFORMATION_CLASS = u32;
    const STATUS_INFO_LENGTH_MISMATCH: NTSTATUS = 0xC0000004_u32 as i32;
    const SYSTEM_PROCESS_INFORMATION: SYSTEM_INFORMATION_CLASS = 5;
    
    #[repr(C)]
    struct SYSTEM_PROCESS_INFORMATION_STRUCT {
        next_entry_offset: u32,
        number_of_threads: u32,
        working_set_private_size: i64,
        hard_fault_count: u32,
        number_of_threads_high_watermark: u32,
        cycle_time: u64,
        create_time: i64,
        user_time: i64,
        kernel_time: i64,
        image_name_length: u16,
        image_name_maximum_length: u16,
        image_name_buffer: *mut u16,
        base_priority: i32,
        unique_process_id: usize,
        inherited_from_unique_process_id: usize,
        handle_count: u32,
        session_id: u32,
        unique_process_key: usize,
    }

    unsafe {
        let ssn = syscalls::syscalls::get_ssn_by_name(obf_macro::obf!("NtQuerySystemInformation").as_str());
        if ssn != 0 {
            let stub = syscalls::syscalls::create_syscall_stub(ssn);
            if !stub.is_null() {
                let nt_query_system_information: extern "system" fn(
                    SYSTEM_INFORMATION_CLASS,
                    *mut c_void,
                    u32,
                    *mut u32,
                ) -> NTSTATUS = std::mem::transmute(stub);

                let mut buffer_size: u32 = 0;
                let mut status = nt_query_system_information(SYSTEM_PROCESS_INFORMATION, std::ptr::null_mut(), 0, &mut buffer_size);
                
                if status == STATUS_INFO_LENGTH_MISMATCH {
                    let mut buffer: Vec<u8> = vec![0; buffer_size as usize];
                    status = nt_query_system_information(SYSTEM_PROCESS_INFORMATION, buffer.as_mut_ptr() as *mut c_void, buffer_size, &mut buffer_size);
                    
                    if status >= 0 { // NT_SUCCESS
                        let mut tree: HashMap<u32, Vec<u32>> = HashMap::new();
                        let mut offset = 0;
                        
                        loop {
                            let process_info = &*(buffer.as_ptr().add(offset) as *const SYSTEM_PROCESS_INFORMATION_STRUCT);
                            let pid = process_info.unique_process_id as u32;
                            let ppid = process_info.inherited_from_unique_process_id as u32;
                            
                            tree.entry(ppid).or_default().push(pid);
                            
                            if process_info.next_entry_offset == 0 {
                                break;
                            }
                            offset += process_info.next_entry_offset as usize;
                        }
                        
                        // BFS to find all descendants in O(N)
                        let mut queue = VecDeque::new();
                        queue.push_back(target_pid);
                        
                        while let Some(current_pid) = queue.pop_front() {
                            if let Some(children) = tree.get(&current_pid) {
                                for &child_pid in children {
                                    if valid_pids.insert(child_pid) {
                                        queue.push_back(child_pid);
                                    }
                                }
                            }
                        }
                    }
                }
                let _ = windows::Win32::System::Memory::VirtualFree(stub, 0, windows::Win32::System::Memory::MEM_RELEASE);
            }
        }
    }
    valid_pids
}

#[cfg(windows)]
struct EnumState {
    valid_pids: HashSet<u32>,
    found_hwnd: Option<windows::Win32::Foundation::HWND>,
}

#[cfg(windows)]
pub fn find_avnc_window(target_pid: Option<u32>) -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM, BOOL, TRUE};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsWindowVisible, GetWindowTextLengthW, GetWindowThreadProcessId};

    let valid_pids = if let Some(pid) = target_pid {
        build_descendant_set(pid)
    } else {
        HashSet::new()
    };

    let mut state = EnumState {
        valid_pids,
        found_hwnd: None,
    };

    unsafe extern "system" fn enum_func(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = unsafe { &mut *(lparam.0 as *mut EnumState) };
        unsafe {
            if IsWindowVisible(hwnd).as_bool() && GetWindowTextLengthW(hwnd) > 0 {
                let mut rect = windows::Win32::Foundation::RECT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rect);
                if (rect.right - rect.left) > 100 && (rect.bottom - rect.top) > 100 {
                    if !state.valid_pids.is_empty() {
                        let mut pid = 0;
                        let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
                        if !state.valid_pids.contains(&pid) {
                            return TRUE; // Continue enumerating
                        }
                    }
                    
                    state.found_hwnd = Some(hwnd);
                    return BOOL(0); // Stop enumerating
                }
            }
        }
        TRUE
    }

    unsafe {
        let _ = EnumWindows(Some(enum_func), LPARAM(&mut state as *mut _ as isize));
    }
    
    state.found_hwnd
}
