import type { Client, ActivityItem, BuildLog } from '@/types';

export const mockClients: Client[] = [
  { id: '1', hwid: 'A1B2-C3D4-E5F6-G7H8', hostname: 'DESKTOP-ADMIN01', username: 'admin', os: 'Windows 11 Pro', ip: '192.168.1.45', country: 'SE', ping: 12, lastSeen: '2s ago', status: 'online', version: '2.1.4' },
  { id: '2', hwid: 'B2C3-D4E5-F6G7-H8I9', hostname: 'WORKSTATION-HR', username: 'linda.k', os: 'Windows 10 Enterprise', ip: '192.168.1.67', country: 'SE', ping: 24, lastSeen: '15s ago', status: 'online', version: '2.1.4' },
  { id: '3', hwid: 'C3D4-E5F6-G7H8-I9J0', hostname: 'LAPTOP-DEV03', username: 'erik.n', os: 'Windows 11 Pro', ip: '192.168.1.89', country: 'NO', ping: 8, lastSeen: '5s ago', status: 'online', version: '2.1.4' },
  { id: '4', hwid: 'D4E5-F6G7-H8I9-J0K1', hostname: 'SERVER-DC01', username: 'SYSTEM', os: 'Windows Server 2022', ip: '192.168.1.10', country: 'SE', ping: 3, lastSeen: '1s ago', status: 'online', version: '2.1.3' },
  { id: '5', hwid: 'E5F6-G7H8-I9J0-K1L2', hostname: 'MACBOOK-FIN', username: 'anna.m', os: 'macOS 14.1', ip: '192.168.1.112', country: 'FI', ping: 31, lastSeen: '1m ago', status: 'online', version: '2.1.4' },
  { id: '6', hwid: 'F6G7-H8I9-J0K1-L2M3', hostname: 'DESKTOP-SALES', username: 'john.d', os: 'Windows 10 Pro', ip: '192.168.1.134', country: 'US', ping: 45, lastSeen: '3m ago', status: 'online', version: '2.1.2' },
  { id: '7', hwid: 'G7H8-I9J0-K1L2-M3N4', hostname: 'UBUNTU-DEV', username: 'devuser', os: 'Ubuntu 22.04', ip: '192.168.1.156', country: 'DE', ping: 18, lastSeen: '8m ago', status: 'offline', version: '2.1.4' },
  { id: '8', hwid: 'H8I9-J0K1-L2M3-N4O5', hostname: 'LAPTOP-MKT', username: 'sarah.w', os: 'Windows 11 Home', ip: '192.168.1.178', country: 'GB', ping: 52, lastSeen: '12m ago', status: 'offline', version: '2.1.3' },
  { id: '9', hwid: 'I9J0-K1L2-M3N4-O5P6', hostname: 'DESKTOP-IT', username: 'mike.r', os: 'Windows 11 Pro', ip: '192.168.1.200', country: 'SE', ping: 7, lastSeen: '30s ago', status: 'online', version: '2.1.4' },
  { id: '10', hwid: 'J0K1-L2M3-N4O5-P6Q7', hostname: 'SURFACE-EXEC', username: 'ceo', os: 'Windows 11 Pro', ip: '192.168.1.222', country: 'SE', ping: 11, lastSeen: '45s ago', status: 'online', version: '2.1.4' },
  { id: '11', hwid: 'K1L2-M3N4-O5P6-Q7R8', hostname: 'DESKTOP-REMOTE', username: ' contractor', os: 'Windows 10 Pro', ip: '10.0.0.45', country: 'IN', ping: 142, lastSeen: '25m ago', status: 'offline', version: '2.1.1' },
  { id: '12', hwid: 'L2M3-N4O5-P6Q7-R8S9', hostname: 'MAC-STUDIO', username: 'designer', os: 'macOS 14.0', ip: '192.168.1.244', country: 'US', ping: 28, lastSeen: '2m ago', status: 'online', version: '2.1.4' },
];

export const mockActivities: ActivityItem[] = [
  { id: '1', timestamp: '2024-01-15 09:32:14', client: 'DESKTOP-ADMIN01', action: 'Remote Desktop', details: 'Session started - 1920x1080', severity: 'low' },
  { id: '2', timestamp: '2024-01-15 09:28:45', client: 'WORKSTATION-HR', action: 'File Download', details: 'Downloaded report_q4.pdf (2.4MB)', severity: 'medium' },
  { id: '3', timestamp: '2024-01-15 09:25:01', client: 'SERVER-DC01', action: 'Shell Access', details: 'PowerShell session opened', severity: 'high' },
  { id: '4', timestamp: '2024-01-15 09:20:33', client: 'LAPTOP-DEV03', action: 'Client Connected', details: 'New client registered - HWID: C3D4...', severity: 'low' },
  { id: '5', timestamp: '2024-01-15 09:15:18', client: 'DESKTOP-SALES', action: 'Registry Edit', details: 'Modified HKLM\\Software\\Policies', severity: 'high' },
  { id: '6', timestamp: '2024-01-15 09:10:52', client: 'MACBOOK-FIN', action: 'Webcam Stream', details: 'Stream started - 1280x720@30fps', severity: 'medium' },
  { id: '7', timestamp: '2024-01-15 09:05:41', client: 'DESKTOP-IT', action: 'Keylogger', details: 'Fetched 1,247 keystrokes', severity: 'medium' },
  { id: '8', timestamp: '2024-01-15 08:58:22', client: 'UBUNTU-DEV', action: 'Client Disconnected', details: 'Connection timeout after 300s', severity: 'low' },
  { id: '9', timestamp: '2024-01-15 08:45:10', client: 'SURFACE-EXEC', action: 'Audio Stream', details: 'Microphone stream started', severity: 'medium' },
  { id: '10', timestamp: '2024-01-15 08:30:05', client: 'DESKTOP-ADMIN01', action: 'Build Deployed', details: 'Client v2.1.4 installed successfully', severity: 'low' },
];

export const mockBuildLogs: BuildLog[] = [
  { timestamp: '09:32:15', message: '[INFO] Initializing build environment...', type: 'info' },
  { timestamp: '09:32:16', message: '[INFO] Loading configuration from build.conf', type: 'info' },
  { timestamp: '09:32:17', message: '[SUCCESS] Configuration validated', type: 'success' },
  { timestamp: '09:32:18', message: '[INFO] Target OS: Windows 11', type: 'info' },
  { timestamp: '09:32:19', message: '[INFO] Build type: Full client', type: 'info' },
  { timestamp: '09:32:20', message: '[INFO] Compiling stub module...', type: 'info' },
  { timestamp: '09:32:22', message: '[SUCCESS] Stub module compiled (24KB)', type: 'success' },
  { timestamp: '09:32:23', message: '[INFO] Injecting payload...', type: 'info' },
  { timestamp: '09:32:25', message: '[WARN] Anti-virus heuristic detected, applying bypass...', type: 'warn' },
  { timestamp: '09:32:28', message: '[SUCCESS] Bypass applied successfully', type: 'success' },
  { timestamp: '09:32:30', message: '[INFO] Packing final executable...', type: 'info' },
  { timestamp: '09:32:35', message: '[SUCCESS] Build complete: client_build_20240115.exe (184KB)', type: 'success' },
  { timestamp: '09:32:35', message: '[INFO] MD5: a3f7c8d2e1b90456f8e2d1c3a4b50789', type: 'info' },
  { timestamp: '09:32:35', message: '[INFO] SHA256: f8e2d1c3a4b50789a3f7c8d2e1b90456...', type: 'info' },
];

export const contextMenuItems = [
  { id: 'remote-desktop' as const, label: 'Remote Desktop', icon: 'monitor', shortcut: 'Ctrl+R' },
  { id: 'avnc' as const, label: 'AVNC', icon: 'cast', shortcut: 'Ctrl+A' },
  { id: 'shell' as const, label: 'Shell', icon: 'terminal', shortcut: 'Ctrl+T' },
  { id: 'file-explorer' as const, label: 'File Explorer', icon: 'folder-open', shortcut: 'Ctrl+E' },
  { id: 'webcam' as const, label: 'Webcam', icon: 'video', shortcut: 'Ctrl+W' },
  { id: 'audio' as const, label: 'Audio Stream', icon: 'volume-2', shortcut: 'Ctrl+U' },
  { id: 'keylogger' as const, label: 'Keylogger', icon: 'keyboard', shortcut: 'Ctrl+K' },
  { id: 'registry' as const, label: 'Registry Editor', icon: 'settings-2', shortcut: 'Ctrl+G' },
  { type: 'separator' as const },
  { id: 'client-controls' as const, label: 'Client Controls', icon: 'sliders', shortcut: 'Ctrl+Shift+C' },
  { id: 'notes' as const, label: 'Notes', icon: 'file-text', shortcut: 'Ctrl+N' },
  { type: 'separator' as const },
  { id: 'disconnect' as const, label: 'Disconnect', icon: 'unplug', shortcut: '', danger: false },
  { id: 'delete' as const, label: 'Delete Client', icon: 'trash-2', shortcut: '', danger: true },
];
