# Project: Cumster RAT Stabilization & UI Harmonization

## Architecture
- `client/src/plugins/avnc`: Implements isolated application launcher (aVNC) running on custom virtual desktops.
- `server/packages/ui/src/views`: Frontend desktop UI built with Dioxus 0.7.
- `shared/src/models`: Shared request/response data models.

## Milestones
| # | Name | Scope | Dependencies | Status |
|---|------|-------|-------------|--------|
| 1 | Exploration & Analysis | Investigate capture loop, window lookup logic, and glassmorphic styling | none | PLANNED |
| 2 | aVNC Backend Stabilization | Fix direct window `BitBlt` capture and implement two-stage fallback window locating | M1 | PLANNED |
| 3 | UI Aesthetic Harmonization | Style `avnc.rs` and `keylogger.rs` to match `remotedesktop` premium dark glassmorphism | M2 | PLANNED |
| 4 | Verification & Hardening | Compile, run tests, audit integrity, and E2E verification | M3 | PLANNED |

## Interface Contracts
### Client ↔ Server (aVNC & Keylogger)
- Existing websocket/QUIC event loop and Dioxus UI components.

## Code Layout
- `client/src/plugins/avnc`: Capture loop, window locating, session handling
- `server/packages/ui/src/views/avnc.rs`: Configuration and launcher view for aVNC
- `server/packages/ui/src/views/keylogger.rs`: Live view and controls for Keylogger
- `server/packages/ui/src/views/remotedesktop`: Premium glassmorphic Remote Desktop aesthetic baseline
