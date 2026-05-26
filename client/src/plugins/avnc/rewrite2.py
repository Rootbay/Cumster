import os

filepath = r"c:\Users\hellich\Desktop\Cumster\client\src\plugins\avnc\mod.rs"

with open(filepath, "r", encoding="utf-8") as f:
    content = f.read()

find_avnc_code = """
#[cfg(windows)]
pub fn find_avnc_window() -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM, BOOL, TRUE};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsWindowVisible, GetWindowTextLengthW};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FOUND_HWND: AtomicUsize = AtomicUsize::new(0);
    FOUND_HWND.store(0, Ordering::SeqCst);

    unsafe extern "system" fn enum_func(hwnd: HWND, _: LPARAM) -> BOOL {
        unsafe {
            if IsWindowVisible(hwnd).as_bool() && GetWindowTextLengthW(hwnd) > 0 {
                FOUND_HWND.store(hwnd.0 as usize, Ordering::SeqCst);
                return BOOL(0);
            }
        }
        TRUE
    }

    unsafe {
        let _ = EnumWindows(Some(enum_func), LPARAM(0));
    }
    
    let val = FOUND_HWND.load(Ordering::SeqCst);
    if val != 0 {
        Some(windows::Win32::Foundation::HWND(val as *mut _))
    } else {
        None
    }
}
"""

if "pub fn find_avnc_window" not in content:
    content = content.replace("#[cfg(windows)]\n#[cfg(test)]\nmod tests {", find_avnc_code + "\n#[cfg(windows)]\n#[cfg(test)]\nmod tests {")

with open(filepath, "w", encoding="utf-8") as f:
    f.write(content)

# Now fix capture/mod.rs
capture_path = r"c:\Users\hellich\Desktop\Cumster\client\src\plugins\remotedesktop\capture\mod.rs"
with open(capture_path, "r", encoding="utf-8") as f:
    capture_content = f.read()

old_get_desktop = """    #[cfg(windows)]
    if is_avnc {
        // We just use the desktop window since we are on the isolated virtual desktop
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;
            let hwnd = GetDesktopWindow();
            target_hwnd = Some(hwnd);
            state.target_hwnd.store(hwnd.0 as usize, Ordering::Release);
        }
    }"""

new_get_desktop = """    #[cfg(windows)]
    if is_avnc {
        // Wait for the window to spawn and find it on the virtual desktop
        for _ in 0..100 {
            if let Some(hwnd) = avnc::find_avnc_window() {
                target_hwnd = Some(hwnd);
                state.target_hwnd.store(hwnd.0 as usize, Ordering::Release);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if target_hwnd.is_none() {
            tracing::error!("aVNC: Could not find application window on virtual desktop");
        }
    }"""
capture_content = capture_content.replace(old_get_desktop, new_get_desktop)

old_bitblt = """                          // On a virtual desktop, BitBlt is perfectly fine and faster than PrintWindow

                          if !capture_ok {
                              if let Err(e) = BitBlt(
                                  *hdc_mem,
                                  0,
                                  0,
                                  physical_w as i32,
                                  physical_h as i32,
                                  *hdc_screen,
                                  src_x,
                                  src_y,
                                  SRCCOPY,
                               ) {"""

new_bitblt = """                          if is_avnc {
                              #[link(name = "user32")]
                              unsafe extern "system" {
                                  fn PrintWindow(
                                      hwnd: windows::Win32::Foundation::HWND,
                                      hdcBlt: windows::Win32::Graphics::Gdi::HDC,
                                      nFlags: u32,
                                  ) -> windows::Win32::Foundation::BOOL;
                              }
                              // PW_RENDERFULLCONTENT = 2
                              if PrintWindow(*hwnd, *hdc_mem, 2).as_bool() {
                                  capture_ok = true;
                              } else {
                                  tracing::warn!("PrintWindow failed on aVNC virtual desktop");
                              }
                          }

                          if !capture_ok {
                              if let Err(e) = BitBlt(
                                  *hdc_mem,
                                  0,
                                  0,
                                  physical_w as i32,
                                  physical_h as i32,
                                  *hdc_screen,
                                  src_x,
                                  src_y,
                                  SRCCOPY,
                               ) {"""
capture_content = capture_content.replace(old_bitblt, new_bitblt)


with open(capture_path, "w", encoding="utf-8") as f:
    f.write(capture_content)

print("done")
