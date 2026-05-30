#![cfg(target_os = "linux")]

use shared::models::remotedesktop::{KeyAction, MouseAction, MouseButton};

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
            // Modifiers & Lock keys
            0x10 | 0xA0 | 0xA1 => 0xFFE1, // XK_Shift_L
            0x11 | 0xA2 | 0xA3 => 0xFFE3, // XK_Control_L
            0x12 | 0xA4 | 0xA5 => 0xFFE9, // XK_Alt_L
            0x5B => 0xFFEB,               // XK_Super_L (Windows/Meta key)
            0x14 => 0xFFE5,               // XK_Caps_Lock
            0x90 => 0xFF7F,               // XK_Num_Lock
            0x91 => 0xFF14,               // XK_Scroll_Lock
            // System Keys
            0x2C => 0xFF61,               // XK_Print
            0x13 => 0xFF13,               // XK_Pause
            0x5D => 0xFF67,               // XK_Menu
            // Punctuation and Symbols
            0xBA => 0x003B,               // XK_semicolon (Windows VK_OEM_1)
            0xBB => 0x003D,               // XK_equal (Windows VK_OEM_PLUS)
            0xBC => 0x002C,               // XK_comma (Windows VK_OEM_COMMA)
            0xBD => 0x002D,               // XK_minus (Windows VK_OEM_MINUS)
            0xBE => 0x002E,               // XK_period (Windows VK_OEM_PERIOD)
            0xBF => 0x002F,               // XK_slash (Windows VK_OEM_2)
            0xC0 => 0x0060,               // XK_grave (Windows VK_OEM_3)
            0xDB => 0x005B,               // XK_bracketleft (Windows VK_OEM_4)
            0xDC => 0x005C,               // XK_backslash (Windows VK_OEM_5)
            0xDD => 0x005D,               // XK_bracketright (Windows VK_OEM_6)
            0xC0..=0xC0 | 0xDE => 0x0027, // XK_apostrophe (Windows VK_OEM_7)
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
