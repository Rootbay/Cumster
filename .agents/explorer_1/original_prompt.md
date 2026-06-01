## 2026-06-01T01:32:21Z
Analyze the virtual desktop window lookup and capture loop in c:\Users\qwertyuiop\source\repos\Cumster-master.
Specifically, review client/src/plugins/avnc/window.rs, desktop.rs, and session.rs.
Investigate how window capture is currently implemented (e.g. PrintWindow vs BitBlt).
Provide a precise strategy to:
- Standardize direct window BitBlt capture from GetWindowDC as the primary capture routine on virtual desktops.
- Reserve PrintWindow only as a secondary fallback.
- Avoid black screens or 0 FPS streaming failures under background virtual desktops.

Verify current file paths and lines. Write your analysis to c:\Users\qwertyuiop\source\repos\Cumster-master\.agents\explorer_1\analysis.md and notify the parent via send_message.
