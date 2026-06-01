# Handoff Report — aVNC Window Locating Strategy

## 1. Observation
- **Target File**: `client/src/plugins/avnc/window.rs`
- **Current Signature of `find_avnc_window`**:
  ```rust
  pub fn find_avnc_window(target_pid: Option<u32>, require_pid_match: bool) -> Option<windows::Win32::Foundation::HWND>
  ```
- **Current Caller Loop in `client/src/plugins/avnc/session.rs`** (lines 65-75):
  ```rust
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
  ```
- **Observations on `build_descendant_set`**: In `window.rs`, `find_avnc_window` invokes `build_descendant_set` in every single-shot call if `require_pid_match` is true, which recursively traverses system processes via NT direct syscalls (`NtQuerySystemInformation`).

---

## 2. Logic Chain
1. **Observation Reference**: Currently, `session.rs` controls the timing, sleep logic, and two-stage fallback (3 seconds / 30 attempts for strict PID match, and 7 seconds / 70 attempts for any visible window fallback).
2. **Observation Reference**: When `require_pid_match` is true, `find_avnc_window` builds the process descendant tree from scratch on every iteration using `build_descendant_set(pid)`.
3. **Reasoning**:
   - Internalizing this entire process inside `find_avnc_window` encapsulates the retry, timing, and fallback logic cleanly.
   - It also allows us to build the descendant tree **exactly once** (before the loop), saving massive CPU overhead caused by repeated direct NT system information queries.
   - Using a two-stage approach (Stage 1: PID descendant filter for the first 3 seconds, Stage 2: capture any visible application window > 100x100 pixels on the private virtual desktop) ensures that if PID descendant tracking fails due to process wrapper edge cases, the fallback still captures the correct window.
   - Since the virtual desktop is private and isolated to the thread/session context, `EnumWindows` only enumerates windows belonging to that desktop, making it completely safe to capture any visible window > 100x100 pixels.

---

## 3. Caveats
- This investigation assumes that the thread calling `find_avnc_window` has already successfully switched to the custom virtual desktop using `desktop.switch_thread()`, which is true for `AvncSession::establish` in `session.rs`.
- We assume no other background applications are running top-level visible windows > 100x100 pixels on the private virtual desktop during the 10-second lookup period.

---

## 4. Conclusion
We have standardized the window locating strategy inside `find_avnc_window` by integrating the two-stage lookup, retry timing, and single-pass descendant tree construction directly into the function. This simplifies the caller logic inside `session.rs` to a single function call, optimizes CPU overhead, and maintains robust fallback capture via private virtual desktops.

---

## 5. Verification Method
- **Inspection Files**: `client/src/plugins/avnc/window.rs` and `client/src/plugins/avnc/session.rs`.
- **Compilation Check**: Run `cargo check --bin client` in the project root directory.
- **Dynamic Tests**: Launch a standard application (e.g., Firefox, Discord) inside the virtual desktop. Confirm it is captured in under 3 seconds using the strict descendant check.
- **Fallback Simulation**: Launch a process with a mock/unrelated PID, or pass `None` to `find_avnc_window` to simulate process-tree tracking failure. Verify that the window is successfully captured under Stage 2 (after the initial 3 seconds).
