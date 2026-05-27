use std::ffi::{c_char, c_void};
use template_skill_shared::{TemplateAction, TemplateResponse};

pub type MessageHandler = extern "C" fn(action_id: u16, data: *const u8, len: usize);

/// Concept of what the C/C++ shellcode would receive
#[repr(C)]
pub struct HostInterface {
    pub state: *mut c_void,
    pub send_response:
        extern "C" fn(state: *mut c_void, plugin_id: u16, data: *const u8, len: usize),
    pub log_info: extern "C" fn(state: *mut c_void, msg: *const c_char),
    pub register_message_handler:
        extern "C" fn(state: *mut c_void, plugin_id: u16, handler: MessageHandler),
    pub is_shutdown_requested: extern "C" fn(state: *mut c_void) -> bool,
}

const PLUGIN_ID: u16 = 100;
static GLOBAL_INTERFACE: std::sync::atomic::AtomicPtr<HostInterface> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// This handler is called by the Rust host when a QUIC message is received for `PLUGIN_ID`.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn handle_message(_action_id: u16, payload: *const u8, payload_len: usize) {
    let _ = std::panic::catch_unwind(|| {
        let ptr = GLOBAL_INTERFACE.load(std::sync::atomic::Ordering::Relaxed);
        let iface = unsafe {
            if ptr.is_null() {
                return;
            }
            &*ptr
        };

        let log = |msg: &str| {
            if let Ok(c_str) = std::ffi::CString::new(msg) {
                (iface.log_info)(iface.state, c_str.as_ptr());
            }
        };

        if payload.is_null() || payload_len == 0 {
            log("Template plugin received empty payload.");
            return;
        }

        let payload_slice = unsafe { std::slice::from_raw_parts(payload, payload_len) };

        match serde_json::from_slice::<TemplateAction>(payload_slice) {
            Ok(action) => {
                let response = match action {
                    TemplateAction::Echo { text } => {
                        log(&format!("Received Echo action: {text}"));
                        TemplateResponse::Echoed {
                            text: format!("{text} [echoed from dynamic plugin]"),
                        }
                    }
                    TemplateAction::Ping => {
                        log("Received Ping action.");
                        TemplateResponse::Pong
                    }
                };

                if let Ok(encoded) = serde_json::to_vec(&response) {
                    (iface.send_response)(iface.state, PLUGIN_ID, encoded.as_ptr(), encoded.len());
                } else {
                    log("Failed to serialize response.");
                }
            }
            Err(e) => {
                log(&format!("Failed to deserialize action: {e}"));
            }
        }
    });
}

/// The actual thread entry point executed by `CreateThread`
/// # Safety
/// `interface_ptr` must be a valid pointer to a `HostInterface`.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn plugin_main(interface_ptr: *mut c_void) -> u32 {
    let result = std::panic::catch_unwind(|| {
        if interface_ptr.is_null() {
            return 1;
        }

        let iface = unsafe { &*(interface_ptr as *const HostInterface) };
        GLOBAL_INTERFACE.store(interface_ptr as *mut HostInterface, std::sync::atomic::Ordering::Relaxed);

        let log = |msg: &str| {
            if let Ok(c_str) = std::ffi::CString::new(msg) {
                (iface.log_info)(iface.state, c_str.as_ptr());
            }
        };

        log("Template dynamic plugin thread started!");

        // Register the message handler with the host so we can receive commands
        (iface.register_message_handler)(iface.state, PLUGIN_ID, handle_message);

        log("Message handler registered successfully. Waiting for shutdown signal...");

        // Keep the thread alive so memory is not lost, but check for shutdown
        loop {
            if (iface.is_shutdown_requested)(iface.state) {
                log("Shutdown signal received. Exiting thread cleanly.");
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        
        0
    });

    result.unwrap_or(2)
}

// For compatibility with DLL loading (sRDI)
#[cfg(windows)]
#[unsafe(no_mangle)]
#[allow(non_snake_case, unused_variables)]
pub extern "system" fn DllMain(
    dll_module: *mut c_void,
    call_reason: u32,
    reserved: *mut c_void,
) -> i32 {
    const DLL_PROCESS_ATTACH: u32 = 1;
    if call_reason == DLL_PROCESS_ATTACH {
        // If sRDI passes the argument via `reserved` (lpReserved)
        if !reserved.is_null() {
            let reserved_usize = reserved as usize;
            std::thread::spawn(move || {
                unsafe { plugin_main(reserved_usize as *mut c_void) };
            });
        }
    }
    1
}
