#![cfg(target_os = "macos")]

use shared::models::remotedesktop::{KeyAction, MouseAction, MouseButton};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::collections::HashMap;
use once_cell::sync::Lazy;

pub type CGEventSourceRef = *mut std::ffi::c_void;
pub type CGEventRef = *mut std::ffi::c_void;
pub type TISInputSourceRef = *mut std::ffi::c_void;
pub type OSStatus = i32;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGPoint {
    pub x: f64,
    pub y: f64,
}

pub type CGMouseButton = u32;
pub const kCGMouseButtonLeft: CGMouseButton = 0;
pub const kCGMouseButtonRight: CGMouseButton = 1;
pub const kCGMouseButtonCenter: CGMouseButton = 2;

pub type CGEventType = u32;
pub const kCGEventLeftMouseDown: CGEventType = 1;
pub const kCGEventLeftMouseUp: CGEventType = 2;
pub const kCGEventRightMouseDown: CGEventType = 3;
pub const kCGEventRightMouseUp: CGEventType = 4;
pub const kCGEventMouseMoved: CGEventType = 5;
pub const kCGEventLeftMouseDragged: CGEventType = 6;
pub const kCGEventRightMouseDragged: CGEventType = 7;
pub const kCGEventOtherMouseDown: CGEventType = 25;
pub const kCGEventOtherMouseUp: CGEventType = 26;

pub type CGScrollEventUnit = u32;
pub const kCGScrollEventUnitPixel: CGScrollEventUnit = 0;
pub const kCGScrollEventUnitLine: CGScrollEventUnit = 1;

pub type CGEventTapLocation = u32;
pub const kCGHIDEventTap: CGEventTapLocation = 0;

pub const kUCKeyActionDown: u16 = 0;
pub const kUCKeyTranslateNoDeadKeysMask: u32 = 1;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    pub fn CGEventCreateMouseEvent(
        source: CGEventSourceRef,
        mouseType: CGEventType,
        mouseCursorPosition: CGPoint,
        mouseButton: CGMouseButton,
    ) -> CGEventRef;

    pub fn CGEventCreateKeyboardEvent(
        source: CGEventSourceRef,
        virtualKey: u16,
        keyDown: bool,
    ) -> CGEventRef;

    pub fn CGEventCreateScrollWheelEvent(
        source: CGEventSourceRef,
        units: CGScrollEventUnit,
        wheelCount: u32,
        wheel1: i32,
    ) -> CGEventRef;

    pub fn CGEventPost(tap: CGEventTapLocation, event: CGEventRef);
}

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    pub fn TISCopyCurrentKeyboardInputSource() -> TISInputSourceRef;
    
    pub fn TISGetInputSourceProperty(
        inputSource: TISInputSourceRef,
        propertyKey: *const std::ffi::c_void,
    ) -> *const std::ffi::c_void;
    
    pub static kTISPropertyUnicodeKeyLayoutData: *const std::ffi::c_void;
    
    pub fn LMGetKbdType() -> u8;
}

#[link(name = "CoreServices", kind = "framework")]
extern "C" {
    pub fn UCKeyTranslate(
        keyLayoutPtr: *const std::ffi::c_void,
        keyCode: u16,
        keyAction: u16,
        modifierKeyState: u32,
        keyboardType: u32,
        keyTranslateOptions: u32,
        deadKeyState: *mut u32,
        maxStringLength: usize,
        actualStringLength: *mut usize,
        unicodeString: *mut u16,
    ) -> OSStatus;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    pub fn CFDataGetBytePtr(theData: *const std::ffi::c_void) -> *const u8;
    pub fn CFRelease(cf: *const std::ffi::c_void);
}

// Track mouse click-drag state statically
static LEFT_DOWN: AtomicBool = AtomicBool::new(false);
static RIGHT_DOWN: AtomicBool = AtomicBool::new(false);

struct LayoutCache {
    current_source: *const std::ffi::c_void,
    char_to_keycode: HashMap<char, u16>,
}

static LAYOUT_CACHE: Lazy<Mutex<LayoutCache>> = Lazy::new(|| {
    Mutex::new(LayoutCache {
        current_source: std::ptr::null(),
        char_to_keycode: HashMap::new(),
    })
});

fn get_mac_keycode_for_char(target_char: char) -> Option<u16> {
    unsafe {
        let current_source = TISCopyCurrentKeyboardInputSource();
        if current_source.is_null() {
            return None;
        }

        let mut cache = LAYOUT_CACHE.lock().unwrap();
        if cache.current_source != current_source {
            // Release the old source
            if !cache.current_source.is_null() {
                CFRelease(cache.current_source);
            }
            // Retain the new one (TISCopyCurrentKeyboardInputSource already returns a +1 retained reference)
            cache.current_source = current_source;
            cache.char_to_keycode.clear();

            let layout_data_ref = TISGetInputSourceProperty(current_source, kTISPropertyUnicodeKeyLayoutData);
            if !layout_data_ref.is_null() {
                let layout_ptr = CFDataGetBytePtr(layout_data_ref);
                if !layout_ptr.is_null() {
                    let keyboard_type = LMGetKbdType() as u32;

                    for keycode in 0..128u16 {
                        if let Some(c) = translate_key(layout_ptr, keycode, 0, keyboard_type) {
                            cache.char_to_keycode.entry(c).or_insert(keycode);
                        }
                        if let Some(c) = translate_key(layout_ptr, keycode, 0x0200, keyboard_type) {
                            cache.char_to_keycode.entry(c).or_insert(keycode);
                        }
                    }
                }
            }
        } else {
            // Already cached, release the duplicate reference returned by TISCopyCurrentKeyboardInputSource
            CFRelease(current_source);
        }

        cache.char_to_keycode.get(&target_char).copied()
    }
}

unsafe fn translate_key(
    layout_ptr: *const std::ffi::c_void,
    keycode: u16,
    modifiers: u32,
    keyboard_type: u32,
) -> Option<char> {
    let mut dead_state: u32 = 0;
    let mut actual_len: usize = 0;
    let mut buf = [0u16; 256];

    let status = UCKeyTranslate(
        layout_ptr,
        keycode,
        kUCKeyActionDown,
        modifiers,
        keyboard_type,
        kUCKeyTranslateNoDeadKeysMask,
        &mut dead_state,
        256,
        &mut actual_len,
        buf.as_mut_ptr(),
    );

    if status == 0 && actual_len > 0 {
        let s = String::from_utf16(&buf[0..actual_len]).ok()?;
        s.chars().next()
    } else {
        None
    }
}

pub fn inject_mouse_input(
    x: f32,
    y: f32,
    button: MouseButton,
    action: MouseAction,
    _target_hwnd_val: usize,
    monitor_left: i32,
    monitor_top: i32,
    monitor_width: i32,
    monitor_height: i32,
) {
    let screen_w = if monitor_width > 0 { monitor_width } else { 1920 };
    let screen_h = if monitor_height > 0 { monitor_height } else { 1080 };

    let target_x = x.clamp(0.0, 1.0) * screen_w as f32 + monitor_left as f32;
    let target_y = y.clamp(0.0, 1.0) * screen_h as f32 + monitor_top as f32;
    let pos = CGPoint { x: target_x as f64, y: target_y as f64 };

    unsafe {
        match action {
            MouseAction::Down => {
                let (event_type, btn) = match button {
                    MouseButton::Left => {
                        LEFT_DOWN.store(true, Ordering::SeqCst);
                        (kCGEventLeftMouseDown, kCGMouseButtonLeft)
                    }
                    MouseButton::Right => {
                        RIGHT_DOWN.store(true, Ordering::SeqCst);
                        (kCGEventRightMouseDown, kCGMouseButtonRight)
                    }
                    MouseButton::Middle => {
                        (kCGEventOtherMouseDown, kCGMouseButtonCenter)
                    }
                    MouseButton::None => return,
                };

                let event = CGEventCreateMouseEvent(std::ptr::null_mut(), event_type, pos, btn);
                if !event.is_null() {
                    CGEventPost(kCGHIDEventTap, event);
                    CFRelease(event);
                }
            }
            MouseAction::Up => {
                let (event_type, btn) = match button {
                    MouseButton::Left => {
                        LEFT_DOWN.store(false, Ordering::SeqCst);
                        (kCGEventLeftMouseUp, kCGMouseButtonLeft)
                    }
                    MouseButton::Right => {
                        RIGHT_DOWN.store(false, Ordering::SeqCst);
                        (kCGEventRightMouseUp, kCGMouseButtonRight)
                    }
                    MouseButton::Middle => {
                        (kCGEventOtherMouseUp, kCGMouseButtonCenter)
                    }
                    MouseButton::None => return,
                };

                let event = CGEventCreateMouseEvent(std::ptr::null_mut(), event_type, pos, btn);
                if !event.is_null() {
                    CGEventPost(kCGHIDEventTap, event);
                    CFRelease(event);
                }
            }
            MouseAction::Scroll { delta } => {
                let ticks = if delta > 0 {
                    (delta / 120).max(1)
                } else if delta < 0 {
                    (delta / 120).min(-1)
                } else {
                    0
                };

                if ticks != 0 {
                    let event = CGEventCreateScrollWheelEvent(
                        std::ptr::null_mut(),
                        kCGScrollEventUnitLine,
                        1,
                        ticks as i32,
                    );
                    if !event.is_null() {
                        CGEventPost(kCGHIDEventTap, event);
                        CFRelease(event);
                    }
                }
            }
            MouseAction::Move | MouseAction::RelativeMove { .. } => {
                let event_type = if LEFT_DOWN.load(Ordering::SeqCst) {
                    kCGEventLeftMouseDragged
                } else if RIGHT_DOWN.load(Ordering::SeqCst) {
                    kCGEventRightMouseDragged
                } else {
                    kCGEventMouseMoved
                };

                let event = CGEventCreateMouseEvent(
                    std::ptr::null_mut(),
                    event_type,
                    pos,
                    kCGMouseButtonLeft,
                );
                if !event.is_null() {
                    CGEventPost(kCGHIDEventTap, event);
                    CFRelease(event);
                }
            }
        }
    }
}

pub fn inject_key_input(vk_code: u16, action: KeyAction, _target_hwnd_val: usize) {
    let mut mac_keycode = None;

    // Try dynamic translation for printable characters
    let target_char = match vk_code {
        // A-Z
        0x41 => Some('a'),
        0x42 => Some('b'),
        0x43 => Some('c'),
        0x44 => Some('d'),
        0x45 => Some('e'),
        0x46 => Some('f'),
        0x47 => Some('g'),
        0x48 => Some('h'),
        0x49 => Some('i'),
        0x4A => Some('j'),
        0x4B => Some('k'),
        0x4C => Some('l'),
        0x4D => Some('m'),
        0x4E => Some('n'),
        0x4F => Some('o'),
        0x50 => Some('p'),
        0x51 => Some('q'),
        0x52 => Some('r'),
        0x53 => Some('s'),
        0x54 => Some('t'),
        0x55 => Some('u'),
        0x56 => Some('v'),
        0x57 => Some('w'),
        0x58 => Some('x'),
        0x59 => Some('y'),
        0x5A => Some('z'),

        // Numbers 0-9
        0x30 => Some('0'),
        0x31 => Some('1'),
        0x32 => Some('2'),
        0x33 => Some('3'),
        0x34 => Some('4'),
        0x35 => Some('5'),
        0x36 => Some('6'),
        0x37 => Some('7'),
        0x38 => Some('8'),
        0x39 => Some('9'),

        // Common symbols
        0xBA => Some(';'),
        0xBB => Some('='),
        0xBC => Some(','),
        0xBD => Some('-'),
        0xBE => Some('.'),
        0xBF => Some('/'),
        0xC0 => Some('`'),
        0xDB => Some('['),
        0xDC => Some('\\'),
        0xDD => Some(']'),
        0xDE => Some('\''),

        _ => None,
    };

    if let Some(tc) = target_char {
        mac_keycode = get_mac_keycode_for_char(tc);
    }

    // Fallback to static mapping if dynamic translation fails or is not applicable
    let final_keycode = mac_keycode.unwrap_or_else(|| {
        match vk_code {
            // A-Z
            0x41 => 0,   // A
            0x42 => 11,  // B
            0x43 => 8,   // C
            0x44 => 2,   // D
            0x45 => 14,  // E
            0x46 => 3,   // F
            0x47 => 5,   // G
            0x48 => 4,   // H
            0x49 => 34,  // I
            0x4A => 38,  // J
            0x4B => 40,  // K
            0x4C => 37,  // L
            0x4D => 46,  // M
            0x4E => 45,  // N
            0x4F => 31,  // O
            0x50 => 35,  // P
            0x51 => 12,  // Q
            0x52 => 15,  // R
            0x53 => 1,   // S
            0x54 => 17,  // T
            0x55 => 32,  // U
            0x56 => 9,   // V
            0x57 => 13,  // W
            0x58 => 7,   // X
            0x59 => 16,  // Y
            0x5A => 6,   // Z

            // Numbers 0-9
            0x30 => 29,  // 0
            0x31 => 18,  // 1
            0x32 => 19,  // 2
            0x33 => 20,  // 3
            0x34 => 21,  // 4
            0x35 => 23,  // 5
            0x36 => 22,  // 6
            0x37 => 26,  // 7
            0x38 => 28,  // 8
            0x39 => 25,  // 9

            // Navigation / Controls
            0x08 => 51,  // Backspace
            0x09 => 48,  // Tab
            0x0D => 36,  // Enter
            0x1B => 53,  // Escape
            0x20 => 49,  // Space
            0x25 => 123, // Left Arrow
            0x26 => 126, // Up Arrow
            0x27 => 124, // Right Arrow
            0x28 => 125, // Down Arrow
            0x2D => 114, // Insert
            0x2E => 117, // Delete (Forward)
            0x24 => 115, // Home
            0x23 => 119, // End
            0x21 => 116, // Page Up
            0x22 => 121, // Page Down

            // Modifiers
            0x10 | 0xA0 | 0xA1 => 56, // Shift (Left)
            0x11 | 0xA2 | 0xA3 => 59, // Control (Left)
            0x12 | 0xA4 | 0xA5 => 58, // Option / Alt
            0x5B | 0x5C => 55,        // Command (Windows key)
            0x14 => 57,               // Caps Lock

            // Function keys
            0x70 => 122, // F1
            0x71 => 120, // F2
            0x72 => 99,  // F3
            0x73 => 118, // F4
            0x74 => 96,  // F5
            0x75 => 97,  // F6
            0x76 => 98,  // F7
            0x77 => 100, // F8
            0x78 => 101, // F9
            0x79 => 109, // F10
            0x7A => 103, // F11
            0x7B => 111, // F12

            // Symbols
            0xBA => 41, // Semicolon
            0xBB => 24, // Equal
            0xBC => 43, // Comma
            0xBD => 27, // Minus
            0xBE => 47, // Period
            0xBF => 44, // Slash
            0xC0 => 50, // Grave / Tilde
            0xDB => 33, // Left Bracket
            0xDC => 42, // Backslash
            0xDD => 30, // Right Bracket
            0xDE => 39, // Quote

            _ => 999, // Unknown
        }
    });

    if final_keycode == 999 {
        return;
    }

    let is_down = match action {
        KeyAction::Down => true,
        KeyAction::Up => false,
    };

    unsafe {
        let event = CGEventCreateKeyboardEvent(std::ptr::null_mut(), final_keycode, is_down);
        if !event.is_null() {
            CGEventPost(kCGHIDEventTap, event);
            CFRelease(event);
        }
    }
}
