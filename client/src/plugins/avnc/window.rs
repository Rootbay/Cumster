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
                    let mut buffer: Vec<u64> = vec![0; (buffer_size as usize + 7) / 8];
                    status = nt_query_system_information(SYSTEM_PROCESS_INFORMATION, buffer.as_mut_ptr() as *mut c_void, buffer_size, &mut buffer_size);
                    
                    if status >= 0 { // NT_SUCCESS
                        let mut tree: HashMap<u32, Vec<u32>> = HashMap::new();
                        let mut offset = 0;
                        
                        loop {
                            let process_info = &*((buffer.as_ptr() as *const u8).add(offset) as *const SYSTEM_PROCESS_INFORMATION_STRUCT);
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
    require_descendant_match: bool,
    found_hwnd: Option<windows::Win32::Foundation::HWND>,
}

#[cfg(windows)]
pub fn find_avnc_window(target_pid: Option<u32>) -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM, BOOL, TRUE};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsWindowVisible, GetWindowThreadProcessId, GetClassNameW, GetWindowTextW, GetWindowLongW, GWL_STYLE};


    unsafe extern "system" fn enum_func(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = unsafe { &mut *(lparam.0 as *mut EnumState) };
        unsafe {
            if IsWindowVisible(hwnd).as_bool() {
                let mut rect = windows::Win32::Foundation::RECT::default();
                let _ = crate::plugins::remotedesktop::windows::get_physical_window_rect(hwnd, &mut rect);
                let w = rect.right - rect.left;
                let h = rect.bottom - rect.top;
                
                let mut class_buf = [0u16; 256];
                let len = GetClassNameW(hwnd, &mut class_buf);
                let class_name = String::from_utf16_lossy(&class_buf[..len as usize]).to_lowercase();
                
                let is_system = class_name == "progman" 
                    || class_name == "workerw" 
                    || class_name == "shell_traywnd" 
                    || class_name == "shell_secondarytraywnd"
                    || class_name == "edgeuiinputtopwndclass"
                    || class_name == "dummydwmlistenerwindow"
                    || class_name == "tabletmodecoverwindow"
                    || class_name.contains("broadcastlistener")
                    || class_name.contains("cicloader")
                    || class_name == "ms_webcheckmonitor"
                    || class_name.contains("nvidia")
                    || class_name.contains("geforce")
                    || class_name == "cef-osc-widget";

                if !is_system && w >= 200 && h >= 200 {
                    let mut matched_descendant = false;
                    let mut pid = 0;
                    if state.require_descendant_match {
                        let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
                        if !state.valid_pids.contains(&pid) {
                            return TRUE; // Continue enumerating
                        }
                        matched_descendant = true;
                    }

                    // Perform check to filter out empty background/helper windows
                    let mut title_buf = [0u16; 512];
                    let title_len = GetWindowTextW(hwnd, &mut title_buf);
                    let title = String::from_utf16_lossy(&title_buf[..title_len as usize]);

                    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
                    let has_caption = (style & 0x00C00000) != 0; // WS_CAPTION
                    let has_thick_frame = (style & 0x00040000) != 0; // WS_THICKFRAME
                    
                    // Main application windows must have a title, and should have a caption or resizable frame
                    let is_valid_app_window = !title.trim().is_empty() && (has_caption || has_thick_frame);

                    crate::debug_log::log_debug(&format!(
                        "enum_func: HWND={:?}, Title='{}', Class='{}', Size={}x{}, Style=0x{:X}, Descendant={}, ValidAppWindow={}",
                        hwnd, title.trim(), class_name, w, h, style, matched_descendant, is_valid_app_window
                    ));

                    // If it is a strict descendant process match on a virtual desktop, we accept it even if style/title check fails
                    if matched_descendant || is_valid_app_window {
                        crate::debug_log::log_debug(&format!("enum_func: ACCEPTED HWND={:?}", hwnd));
                        state.found_hwnd = Some(hwnd);
                        return BOOL(0); // Stop enumerating
                    }
                }
            }
        }
        TRUE
    }

    crate::debug_log::log_debug(&format!("find_avnc_window: Started. target_pid={:?}", target_pid));

    // Stage 1 (Strict PID Descendant Match): first 3 seconds (30 attempts at 100ms intervals)
    for i in 0..30 {
        let descendant_set = if let Some(pid) = target_pid {
            build_descendant_set(pid)
        } else {
            HashSet::new()
        };

        let mut state = EnumState {
            valid_pids: descendant_set,
            require_descendant_match: true,
            found_hwnd: None,
        };

        unsafe {
            let _ = EnumWindows(Some(enum_func), LPARAM(&mut state as *mut _ as isize));
        }

        if let Some(hwnd) = state.found_hwnd {
            crate::debug_log::log_debug(&format!("find_avnc_window: Stage 1 success on attempt {}. HWND={:?}", i + 1, hwnd));
            return Some(hwnd);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    crate::debug_log::log_debug("find_avnc_window: Stage 1 failed. Moving to Stage 2 fallback.");

    // Stage 2 (Fallback Desktop Window Match): subsequent 7 seconds (70 attempts at 100ms intervals)
    for i in 0..70 {
        let mut state = EnumState {
            valid_pids: HashSet::new(),
            require_descendant_match: false,
            found_hwnd: None,
        };

        unsafe {
            let _ = EnumWindows(Some(enum_func), LPARAM(&mut state as *mut _ as isize));
        }

        if let Some(hwnd) = state.found_hwnd {
            crate::debug_log::log_debug(&format!("find_avnc_window: Stage 2 success on attempt {}. HWND={:?}", i + 1, hwnd));
            return Some(hwnd);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    crate::debug_log::log_debug("find_avnc_window: FAILED to find any target window.");
    None
}
