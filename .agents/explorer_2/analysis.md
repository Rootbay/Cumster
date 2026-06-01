# Analysis of aVNC Window Locating Strategy

## Executive Summary
This analysis details the window locating strategy inside `client/src/plugins/avnc/window.rs` and provides a precise two-stage fallback window locating strategy to be standardized inside `find_avnc_window`. By consolidating the lookup logic, retry mechanism, and fallback stages inside `find_avnc_window`, we simplify the caller code in `session.rs`, enhance readability, and ensure reliable capture of isolated applications spawned on private virtual desktops, even in the presence of process tree tracking failures (such as with complex browser wrappers).

---

## 1. Problem Boundary & Current State

### 1.1 Existing Implementation
Currently, the process of finding the spawned application window is split awkwardly between `client/src/plugins/avnc/session.rs` and `client/src/plugins/avnc/window.rs`:

1. **`client/src/plugins/avnc/window.rs`** provides `find_avnc_window`, which performs a **single-shot scan** of windows on the current thread's desktop using `EnumWindows`. It accepts a `require_pid_match: bool` parameter:
   - If `require_pid_match` is `true`, it builds the set of descendants using `build_descendant_set(pid)` (which leverages direct NT syscalls via `NtQuerySystemInformation` to perform an O(N) BFS process tree traversal) and strictly validates that the candidate window's PID exists in this set.
   - If `require_pid_match` is `false`, it matches any visible window > 100x100 pixels.
2. **`client/src/plugins/avnc/session.rs`** manages the **timing and retry loop** (lines 65-75) during session establishment:
   - It performs up to 100 iterations (10 seconds total) at 100ms intervals.
   - For the first 30 iterations (3 seconds), it sets `require_pid` to `true`.
   - For the remaining 70 iterations (7 seconds), it sets `require_pid` to `false`, falling back to any visible application window.

### 1.2 Identified Architectural Shortcoming
- **Coupled & Fragile**: The timing loop and two-stage logic are leaked to `session.rs`, which makes `find_avnc_window` less self-contained and harder to reuse or maintain.
- **Redundant Set Recreation**: In the current design, if `require_pid_match` is true, the caller calls `find_avnc_window` repeatedly, which calls `build_descendant_set` inside every loop iteration. This repeatedly invokes direct syscalls to query all processes on the system, creating significant CPU overhead and performance degradation during lookup.

---

## 2. Proposed Two-Stage Fallback Strategy (Standardized)

We propose moving the retry, timing, and fallback logic entirely **inside `find_avnc_window`**. The caller in `session.rs` will be simplified to a single clean call: `let target_hwnd = find_avnc_window(target_pid);`.

### 2.1 The Two Stages of the Strategy
1. **Stage 1 (Strict PID Descendant Match)**:
   - Duration: First 3 seconds (30 attempts at 100ms intervals).
   - Logic: First, call `build_descendant_set(target_pid)` **exactly once** to retrieve all descendants. In each loop iteration, run `EnumWindows` and match the window handle if it belongs to any process in the descendant set.
2. **Stage 2 (Fallback Desktop Window Match)**:
   - Duration: Subsequent 7 seconds (70 attempts at 100ms intervals).
   - Logic: If Stage 1 fails, run `EnumWindows` and capture **any visible top-level application window > 100x100 pixels** on the current virtual desktop.
   - **Why this is safe**: Because `avnc_desktop` is a private, isolated virtual desktop created for this session, and the calling thread has switched to it (`desktop.switch_thread()`), there are no other user or system windows present. Any visible window matching the size threshold is guaranteed to be the target application window, circumventing any process tree tracking failures (such as wrapper/launcher edge cases).

---

## 3. Proposed Code Diffs

### 3.1 Proposed Changes to `client/src/plugins/avnc/window.rs`
Below is the proposed implementation to standardize the two-stage logic inside `window.rs`. It resolves the repeated process tree query by calling `build_descendant_set` once.

```rust
<<<<
pub fn find_avnc_window(target_pid: Option<u32>, require_pid_match: bool) -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM, BOOL, TRUE};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsWindowVisible, GetWindowTextLengthW, GetWindowThreadProcessId};

    let valid_pids = if let Some(pid) = target_pid
        && require_pid_match {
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
====
pub fn find_avnc_window(target_pid: Option<u32>) -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM, BOOL, TRUE};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsWindowVisible, GetWindowTextLengthW, GetWindowThreadProcessId};
    use std::time::Duration;

    // Helper closure to perform a single-shot EnumWindows check
    let scan_desktop_windows = |valid_pids: &HashSet<u32>| -> Option<HWND> {
        let mut state = EnumState {
            valid_pids: valid_pids.clone(),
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
                                return TRUE; // PID didn't match, continue searching
                            }
                        }
                        
                        state.found_hwnd = Some(hwnd);
                        return BOOL(0); // Found target window, stop enumeration
                    }
                }
            }
            TRUE
        }

        unsafe {
            let _ = EnumWindows(Some(enum_func), LPARAM(&mut state as *mut _ as isize));
        }
        
        state.found_hwnd
    };

    // --- STAGE 1: Strict PID Descendant Match (0 - 3 seconds, 30 attempts) ---
    let descendant_pids = if let Some(pid) = target_pid {
        build_descendant_set(pid)
    } else {
        HashSet::new()
    };

    if !descendant_pids.is_empty() {
        tracing::info!("aVNC Window Lookup: Stage 1 - Attempting strict PID descendant match (up to 3 seconds)");
        for attempt in 1..=30 {
            if let Some(hwnd) = scan_desktop_windows(&descendant_pids) {
                tracing::info!("aVNC Window Lookup: Successfully matched descendant window {:?} on attempt {}", hwnd, attempt);
                return Some(hwnd);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        tracing::warn!("aVNC Window Lookup: Stage 1 failed (strict PID descendant match timed out after 3 seconds)");
    }

    // --- STAGE 2: Fallback Desktop Window Match (3 - 10 seconds, 70 attempts) ---
    tracing::info!("aVNC Window Lookup: Stage 2 - Falling back to capturing any visible application window > 100x100 pixels on private virtual desktop (up to 7 seconds)");
    let empty_pids = HashSet::new();
    for attempt in 1..=70 {
        if let Some(hwnd) = scan_desktop_windows(&empty_pids) {
            tracing::info!("aVNC Window Lookup: Successfully matched fallback window {:?} on attempt {}", hwnd, attempt);
            return Some(hwnd);
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    tracing::error!("aVNC Window Lookup: Both lookup stages failed. No suitable window found.");
    None
}
>>>>
```

### 3.2 Proposed Changes to `client/src/plugins/avnc/session.rs`
Simplify the session establishment logic by offloading the retry loop entirely to `find_avnc_window`.

```rust
<<<<
        let mut target_hwnd: Option<HWND> = None;
        // Wait for the window to spawn and find it on the virtual desktop
        for i in 0..100 {
            let require_pid = i < 30; // First 3 seconds, require strict PID match, then fallback to any visible window on custom desktop
            if let Some(hwnd) = find_avnc_window(target_pid, require_pid) {
                target_hwnd = Some(hwnd);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }

        let hwnd = target_hwnd.ok_or_else(|| {
            tracing::error!("aVNC: Could not find application window on virtual desktop");
            anyhow::anyhow!("aVNC window not found")
        })?;
====
        // Wait for the window to spawn and find it on the virtual desktop (encapsulated two-stage lookup)
        let hwnd = find_avnc_window(target_pid).ok_or_else(|| {
            tracing::error!("aVNC: Could not find application window on virtual desktop");
            anyhow::anyhow!("aVNC window not found")
        })?;
>>>>
```

---

## 4. Verification Plan

1. **Compilation Check**: Run `cargo check --bin client` to ensure there are no syntax or type mismatches across `window.rs`, `mod.rs`, and `session.rs`.
2. **Behavioral Testing**: Spawn a standard test application using `AvncSession::establish`.
   - **Verification of Stage 1**: Ensure the spawned application window is resolved immediately under Stage 1 (usually within the first few attempts). Inspect the tracing output for `Successfully matched descendant window`.
   - **Verification of Stage 2 (Edge Case Simulation)**: Force process tree tracking to fail by passing `None` as `target_pid` or calling `find_avnc_window` with a dummy PID. Verify that lookup succeeds after 3 seconds under Stage 2 and inspect logs for `Successfully matched fallback window`.
3. **Performance Profiling**: Run process-tree intensive spawns to confirm the omission of repeated `build_descendant_set` calls drastically reduces CPU usage during the lookup interval.
