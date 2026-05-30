use shared::models::remotedesktop::{KeyAction, MouseAction, MouseButton};

#[cfg(windows)]
pub fn inject_mouse_input(x: f32, y: f32, _button: MouseButton, action: MouseAction, target_hwnd_val: usize, monitor_left: i32, monitor_top: i32, monitor_width: i32, monitor_height: i32) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_MOUSE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
        MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE,
        MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL,
        MOUSEINPUT, SendInput,
    };


    let mut out_dx = 0;
    let mut out_dy = 0;
    let mut flags = MOUSE_EVENT_FLAGS(0);

    if x >= 0.0 && y >= 0.0 {
        if target_hwnd_val != 0 {
            use windows::Win32::UI::WindowsAndMessaging::{
                GetWindowRect, RealChildWindowFromPoint, PostMessageW,
                WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
                WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
                WM_ACTIVATE, WM_NCACTIVATE, WA_ACTIVE, WM_SETFOCUS,
            };
            use windows::Win32::Graphics::Gdi::ScreenToClient;
            use windows::Win32::Foundation::{HWND, WPARAM, LPARAM, POINT};

            let top_hwnd = HWND(target_hwnd_val as isize);
            let mut rect = windows::Win32::Foundation::RECT::default();
            if unsafe { GetWindowRect(top_hwnd, &mut rect).is_ok() } {
                let win_w = (rect.right - rect.left) as f32;
                let win_h = (rect.bottom - rect.top) as f32;

                let parent_x = (x.clamp(0.0, 1.0) * win_w) as i32;
                let parent_y = (y.clamp(0.0, 1.0) * win_h) as i32;

                // Calculate absolute screen coordinate first to bypass title bar offsets
                let screen_pt = POINT {
                    x: rect.left + parent_x,
                    y: rect.top + parent_y,
                };

                let mut active_hwnd = top_hwnd;
                loop {
                    // Map screen point to active window client coordinates for child drilling lookup
                    let mut client_pt = screen_pt;
                    unsafe {
                        let _ = ScreenToClient(active_hwnd, &mut client_pt);
                    }
                    let child = unsafe { RealChildWindowFromPoint(active_hwnd, client_pt) };
                    if child.0 == 0 || child == active_hwnd {
                        break;
                    }
                    active_hwnd = child;
                }

                // Map screen point to the deepest targeted child's client coordinates for input dispatch
                let mut pt_client = screen_pt;
                unsafe {
                    let _ = ScreenToClient(active_hwnd, &mut pt_client);
                }

                let packed_coords = ((pt_client.y as u32) << 16) | (pt_client.x as u32 & 0xFFFF);

                // Post background activation messages to trick window into feeling active
                unsafe {
                    let _ = PostMessageW(active_hwnd, WM_NCACTIVATE, WPARAM(1), LPARAM(0));
                    let _ = PostMessageW(active_hwnd, WM_ACTIVATE, WPARAM(WA_ACTIVE as usize), LPARAM(0));
                    let _ = PostMessageW(active_hwnd, WM_SETFOCUS, WPARAM(0), LPARAM(0));
                }

                let (msg, wparam) = match action {
                    MouseAction::Down => {
                        match _button {
                            MouseButton::Left => (WM_LBUTTONDOWN, WPARAM(0x0001)),
                            MouseButton::Right => (WM_RBUTTONDOWN, WPARAM(0x0002)),
                            MouseButton::Middle => (WM_MBUTTONDOWN, WPARAM(0x0010)),
                            MouseButton::None => (WM_MOUSEMOVE, WPARAM(0)),
                        }
                    }
                    MouseAction::Up => {
                        match _button {
                            MouseButton::Left => (WM_LBUTTONUP, WPARAM(0)),
                            MouseButton::Right => (WM_RBUTTONUP, WPARAM(0)),
                            MouseButton::Middle => (WM_MBUTTONUP, WPARAM(0)),
                            MouseButton::None => (WM_MOUSEMOVE, WPARAM(0)),
                        }
                    }
                    MouseAction::Move => (WM_MOUSEMOVE, WPARAM(0)),
                    MouseAction::Scroll { delta } => {
                        let abs_x = rect.left + parent_x;
                        let abs_y = rect.top + parent_y;
                        let wp = ((delta as u32) << 16) as usize;
                        let lp = ((abs_y as u32) << 16) | (abs_x as u32 & 0xFFFF);
                        unsafe {
                            let _ = PostMessageW(active_hwnd, WM_MOUSEWHEEL, WPARAM(wp), LPARAM(lp as isize));
                        }
                        return;
                    }
                    MouseAction::RelativeMove { .. } => return,
                };

                unsafe {
                    let _ = PostMessageW(active_hwnd, msg, wparam, LPARAM(packed_coords as isize));
                }
            }
            return;
        } else {
            // Full desktop mapping
            use windows::Win32::UI::WindowsAndMessaging::{
                GetSystemMetrics, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN
            };
            let v_left = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
            let v_top = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
            let v_width = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
            let v_height = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };

            let mut abs_x = monitor_left + (x * monitor_width as f32) as i32;
            let mut abs_y = monitor_top + (y * monitor_height as f32) as i32;
            if monitor_width == 0 || monitor_height == 0 {
                // Fallback if dimensions aren't loaded yet
                abs_x = (x * v_width as f32) as i32;
                abs_y = (y * v_height as f32) as i32;
            }

            let norm_x = (abs_x - v_left) as f32 / v_width as f32;
            let norm_y = (abs_y - v_top) as f32 / v_height as f32;

            out_dx = (norm_x.clamp(0.0, 1.0) * 65535.0) as i32;
            out_dy = (norm_y.clamp(0.0, 1.0) * 65535.0) as i32;
            flags |= MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MOVE | MOUSEEVENTF_VIRTUALDESK;
        }
    }

    let mut mouse_data: u32 = 0;

    match action {
        MouseAction::Down => {
            flags |= match _button {
                MouseButton::Left => MOUSEEVENTF_LEFTDOWN,
                MouseButton::Right => MOUSEEVENTF_RIGHTDOWN,
                MouseButton::Middle => MOUSEEVENTF_MIDDLEDOWN,
                MouseButton::None => MOUSE_EVENT_FLAGS(0),
            };
        }
        MouseAction::Up => {
            flags |= match _button {
                MouseButton::Left => MOUSEEVENTF_LEFTUP,
                MouseButton::Right => MOUSEEVENTF_RIGHTUP,
                MouseButton::Middle => MOUSEEVENTF_MIDDLEUP,
                MouseButton::None => MOUSE_EVENT_FLAGS(0),
            };
        }
        MouseAction::Move => {
            // Just move, flags already include MOUSEEVENTF_MOVE
        }
        MouseAction::RelativeMove { dx, dy } => {
            flags = MOUSEEVENTF_MOVE; // Remove ABSOLUTE and VIRTUALDESK
            out_dx = dx;
            out_dy = dy;
        }
        MouseAction::Scroll { delta } => {
            flags |= MOUSEEVENTF_WHEEL;
            mouse_data = i32::from(delta) as u32; // Sign-extend i16 → i32 → u32
        }
    }

    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: out_dx,
                dy: out_dy,
                mouseData: mouse_data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(windows)]
pub fn inject_key_input(vk_code: u16, action: KeyAction, target_hwnd_val: usize) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
        KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VIRTUAL_KEY,
    };


    if target_hwnd_val != 0 {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowThreadProcessId, GetGUIThreadInfo, GUITHREADINFO, PostMessageW,
            WM_KEYDOWN, WM_KEYUP, WM_ACTIVATE, WM_NCACTIVATE, WA_ACTIVE, WM_SETFOCUS,
        };
        use windows::Win32::System::Threading::GetCurrentThreadId;
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardState, SetKeyboardState};
        use windows::Win32::Foundation::{HWND, WPARAM, LPARAM, TRUE, FALSE, BOOL};

        #[link(name = "user32")]
        unsafe extern "system" {
            fn AttachThreadInput(idAttach: u32, idAttachTo: u32, fAttach: BOOL) -> BOOL;
        }

        let top_hwnd = HWND(target_hwnd_val as isize);
        let thread_id = unsafe { GetWindowThreadProcessId(top_hwnd, None) };
        let mut active_hwnd = top_hwnd;

        if thread_id != 0 {
            let mut gui_info = GUITHREADINFO::default();
            gui_info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
            unsafe {
                if GetGUIThreadInfo(thread_id, &mut gui_info).is_ok() && gui_info.hwndFocus.0 != 0 {
                    active_hwnd = gui_info.hwndFocus;
                }
            }
        }

        // Post background activation messages to keep the child window active
        unsafe {
            let _ = PostMessageW(active_hwnd, WM_NCACTIVATE, WPARAM(1), LPARAM(0));
            let _ = PostMessageW(active_hwnd, WM_ACTIVATE, WPARAM(WA_ACTIVE as usize), LPARAM(0));
            let _ = PostMessageW(active_hwnd, WM_SETFOCUS, WPARAM(0), LPARAM(0));
        }

        let scan_code = unsafe { MapVirtualKeyW(u32::from(vk_code), MAPVK_VK_TO_VSC) } as u32;
        let is_extended = matches!(
            vk_code,
            0x21..=0x28 | 0x2D | 0x2E | 0x5B | 0x5C | 0xA1 | 0xA3 | 0xA5
        );
        let ext_bit = if is_extended { 1 << 24 } else { 0 };

        let (msg, lparam) = match action {
            KeyAction::Down => {
                (WM_KEYDOWN, ((scan_code << 16) | 1 | ext_bit) as isize)
            }
            KeyAction::Up => {
                (WM_KEYUP, ((scan_code << 16) | 1 | ext_bit | (1 << 30) | (1 << 31)) as isize)
            }
        };

        unsafe {
            let current_thread = GetCurrentThreadId();
            let target_thread = GetWindowThreadProcessId(active_hwnd, None);
            let mut attached = false;

            if target_thread != 0 && current_thread != target_thread {
                attached = AttachThreadInput(current_thread, target_thread, TRUE).as_bool();
            }

            if attached {
                let mut kb_state = [0u8; 256];
                let _ = GetKeyboardState(&mut kb_state);
                if (vk_code as usize) < 256 {
                    if matches!(action, KeyAction::Down) {
                        kb_state[vk_code as usize] |= 0x80;
                    } else {
                        kb_state[vk_code as usize] &= !0x80;
                    }
                    let _ = SetKeyboardState(&kb_state);
                }
            }

            let _ = PostMessageW(active_hwnd, msg, WPARAM(vk_code as usize), LPARAM(lparam));

            if attached {
                let _ = AttachThreadInput(current_thread, target_thread, FALSE);
            }
        }
        return;
    }

    let scan_code = unsafe { MapVirtualKeyW(u32::from(vk_code), MAPVK_VK_TO_VSC) } as u16;

    let mut flags = match action {
        KeyAction::Down => KEYEVENTF_SCANCODE,
        KeyAction::Up => KEYEVENTF_KEYUP | KEYEVENTF_SCANCODE,
    };

    // Extended keys: right-side modifiers, arrow keys, Insert/Delete/Home/End/PgUp/PgDn, numpad Enter/Divide
    let is_extended = matches!(
        vk_code,
        0x21..=0x28 | 0x2D | 0x2E | 0x5B | 0x5C | 0xA1 | 0xA3 | 0xA5
    );
    if is_extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: scan_code,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(target_os = "linux")]
pub fn inject_mouse_input(x: f32, y: f32, button: MouseButton, action: MouseAction, _target_hwnd_val: usize, _monitor_left: i32, _monitor_top: i32, monitor_width: i32, monitor_height: i32) {
    let xlib = match x11_dl::xlib::Xlib::open() {
        Ok(l) => l,
        Err(_) => return,
    };
    let xtest = match x11_dl::xtest::XTest::open() {
        Ok(t) => t,
        Err(_) => return,
    };

    unsafe {
        let display = (xlib.XOpenDisplay)(std::ptr::null());
        if display.is_null() {
            return;
        }

        let screen = (xlib.XDefaultScreen)(display);
        
        let screen_w = if monitor_width > 0 { monitor_width } else { (xlib.XDisplayWidth)(display, screen) as i32 };
        let screen_h = if monitor_height > 0 { monitor_height } else { (xlib.XDisplayHeight)(display, screen) as i32 };

        if x >= 0.0 && y >= 0.0 {
            let target_x = (x.clamp(0.0, 1.0) * screen_w as f32) as i32;
            let target_y = (y.clamp(0.0, 1.0) * screen_h as f32) as i32;
            (xtest.XTestFakeMotionEvent)(display, -1, target_x, target_y, 0);
        }

        let button_val = match button {
            MouseButton::Left => 1,
            MouseButton::Middle => 2,
            MouseButton::Right => 3,
            MouseButton::None => 0,
        };

        match action {
            MouseAction::Down => {
                if button_val > 0 {
                    (xtest.XTestFakeButtonEvent)(display, button_val, 1, 0);
                }
            }
            MouseAction::Up => {
                if button_val > 0 {
                    (xtest.XTestFakeButtonEvent)(display, button_val, 0, 0);
                }
            }
            MouseAction::Scroll { delta } => {
                let btn = if delta > 0 { 4 } else { 5 };
                let clicks = (delta.abs() / 120).max(1);
                for _ in 0..clicks {
                    (xtest.XTestFakeButtonEvent)(display, btn, 1, 0);
                    (xtest.XTestFakeButtonEvent)(display, btn, 0, 0);
                }
            }
            MouseAction::RelativeMove { dx, dy } => {
                (xtest.XTestFakeRelativeMotionEvent)(display, dx, dy, 0);
            }
            MouseAction::Move => {}
        }

        (xlib.XFlush)(display);
        (xlib.XCloseDisplay)(display);
    }
}

#[cfg(target_os = "linux")]
pub fn inject_key_input(vk_code: u16, action: KeyAction, _target_hwnd_val: usize) {
    let xlib = match x11_dl::xlib::Xlib::open() {
        Ok(l) => l,
        Err(_) => return,
    };
    let xtest = match x11_dl::xtest::XTest::open() {
        Ok(t) => t,
        Err(_) => return,
    };

    unsafe {
        let display = (xlib.XOpenDisplay)(std::ptr::null());
        if display.is_null() {
            return;
        }

        // Map Windows virtual keycodes to X11 keysyms
        let keysym: u64 = match vk_code {
            // A-Z
            0x41..=0x5A => u64::from(vk_code) + 0x20, // Lowercase ASCII
            // Numbers 0-9
            0x30..=0x39 => u64::from(vk_code),
            // Function Keys F1-F12
            0x70..=0x7B => u64::from(vk_code) - 0x70 + 0xFFBE,
            // Backspace, Tab, Enter, Escape, Space
            0x08 => 0xFF08, // XK_BackSpace
            0x09 => 0xFF09, // XK_Tab
            0x0D => 0xFF0D, // XK_Return
            0x1B => 0xFF1B, // XK_Escape
            0x20 => 0x0020, // XK_space
            // Navigation
            0x25 => 0xFF51, // XK_Left
            0x26 => 0xFF52, // XK_Up
            0x27 => 0xFF53, // XK_Right
            0x28 => 0xFF54, // XK_Down
            0x2E => 0xFFFF, // XK_Delete
            0x2D => 0xFF63, // XK_Insert
            0x24 => 0xFF50, // XK_Home
            0x23 => 0xFF57, // XK_End
            0x21 => 0xFF55, // XK_Prior (Page Up)
            0x22 => 0xFF56, // XK_Next (Page Down)
            // Modifiers
            0x10 | 0xA0 | 0xA1 => 0xFFE1, // XK_Shift_L
            0x11 | 0xA2 | 0xA3 => 0xFFE3, // XK_Control_L
            0x12 | 0xA4 | 0xA5 => 0xFFE9, // XK_Alt_L
            0x5B => 0xFFEB,               // XK_Super_L (Windows/Meta key)
            _ => 0,
        };

        if keysym > 0 {
            let keycode = (xlib.XKeysymToKeycode)(display, keysym);
            if keycode > 0 {
                let is_press = match action {
                    KeyAction::Down => 1,
                    KeyAction::Up => 0,
                };
                (xtest.XTestFakeKeyEvent)(display, u32::from(keycode), is_press, 0);
            }
        }

        (xlib.XFlush)(display);
        (xlib.XCloseDisplay)(display);
    }
}

