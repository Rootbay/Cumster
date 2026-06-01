## 2026-06-01T03:33:38Z
Implement the stabilization of the virtual desktop window lookup and GDI capture loop, and harmonize the UI designs of the AVNC and Keylogger views to match the premium dark glassmorphic Remote Desktop aesthetic.

### 1. aVNC Window Locating Strategy & Cleanup
- Target Files: `client/src/plugins/avnc/window.rs`, `client/src/plugins/avnc/session.rs`
- **window.rs**: Modify `find_avnc_window` to encapsulate the two-stage lookup.
  - Signature: `pub fn find_avnc_window(target_pid: Option<u32>) -> Option<windows::Win32::Foundation::HWND>`
  - Stage 1 (Strict PID Descendant Match): Call `build_descendant_set(pid)` exactly once before the loop (to optimize CPU). For the first 3 seconds (30 attempts at 100ms intervals), run EnumWindows and match only if the window PID is in the descendant set.
  - Stage 2 (Fallback Desktop Window Match): Subsequent 7 seconds (70 attempts at 100ms intervals) fall back to matching any visible top-level application window > 100x100 pixels on the thread's desktop (using an empty set of PIDs).
- **session.rs**: Simplify the session establishment logic (around lines 65-75). Remove the redundant timing loop and replace with:
  ```rust
  let hwnd = find_avnc_window(target_pid).ok_or_else(|| {
      tracing::error!("aVNC: Could not find application window on virtual desktop");
      anyhow::anyhow!("aVNC window not found")
  })?;
  ```

### 2. GDI Capture Background Thread Desktop Synchronization & Fallback
- Target File: `client/src/plugins/remotedesktop/windows/capture.rs`
- **gdi_worker_thread_loop**: Synchronize the newly spawned worker thread's desktop to the target window's virtual desktop.
  - Retrieve the target window `hwnd` and query its thread's desktop context via:
    `let thread_id = unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(hwnd, None) };`
  - Retrieve the desktop: `let hdesk = unsafe { windows::Win32::System::StationsAndDesktops::GetThreadDesktop(thread_id) };`
  - Attach the worker thread: `let _ = unsafe { windows::Win32::System::StationsAndDesktops::SetThreadDesktop(hdesk) };`
  - Retrieve `pixel_ptr` from the current GdiBuffer (`buffer.pixel_ptr`) and pass it to `capture_gdi_frame`.
- **capture_gdi_frame**: Add `pixel_ptr: *mut std::ffi::c_void` parameter to check the captured pixel buffer.
  - If `BitBlt` succeeds but the frame is blank (a fast sampling check + full block check showing all pixels are 0x00000000 or 0xFF000000), set `blit_successful = false`.
  - If `BitBlt` failed or `blit_successful` is false, fallback to `PrintWindow(hwnd, hdc_mem, 2)` (PW_RENDERFULLCONTENT).

### 3. Harmonize UI Designs to Premium Glassmorphism
- Target Files: `server/packages/ui/src/views/avnc.rs`, `server/packages/ui/src/views/keylogger.rs`
- **avnc.rs**:
  - Replace the connected toolbar range input with a custom, highly styled premium range input container with a custom `<input type="range" class="premium-range-slider">`.
  - Style the range slider value badge with an elegant mono orange font.
  - Style the "Stop Session" button as a beautiful glass square button with glowing red interactive scale transitions.
  - Add custom range slider styles (for track and thumb) inside the stylesheet string at the bottom.
- **keylogger.rs**:
  - Change page container background class to `#0a0a0f`.
  - Redesign Header using `bg-[var(--surface-glass)] border-b border-[var(--border-subtle)] backdrop-blur-md`.
  - Upgrade the search input box to a beautiful glowing glass box using Tailwind focus transitions.
  - Redesign the live streaming / offline recording controls using high-fidelity glowing orange button states (`var(--accent)`).
  - Transform log item block types (`Clipboard`, `Sensitive Input`, `Window`, `UiError`, `UiSuccess`) to use a custom `.keylog-card` style.
  - Upgrade Sensitive Input Fields (Credential entries) with a premium glowing amber shield design: `"inline-flex items-center gap-2 px-2.5 py-0.5 rounded bg-[var(--accent-dim)] border border-[var(--accent)]/35 text-[var(--accent)]"`.
  - Embed the custom CSS for `.keylog-card` and its hover effects using a `style { ... }` tag inside the component layout.

### Verification Criteria:
- Run `cargo check --workspace` to ensure there are no compilation errors and no warnings in the modified files.
- Run `cargo test --workspace` to verify all 21 unit/integration tests compile and pass perfectly.
- Document compilation and testing command outputs in your handoff report.
