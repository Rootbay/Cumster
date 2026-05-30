export interface Client {
  id: string;
  hwid: string;
  hostname: string;
  username: string;
  os: string;
  ip: string;
  country: string;
  ping: number;
  lastSeen: string;
  status: 'online' | 'offline';
  version: string;
}

export interface ActivityItem {
  id: string;
  timestamp: string;
  client: string;
  action: string;
  details: string;
  severity: 'high' | 'medium' | 'low';
}

export interface BuildConfig {
  ip: string;
  port: number;
  sleepInterval: number;
  targetOS: 'windows' | 'linux' | 'macos';
  buildType: 'stub' | 'full';
  spoofMetadata: boolean;
  filename: string;
}

export interface BuildLog {
  timestamp: string;
  message: string;
  type: 'info' | 'success' | 'error' | 'warn';
}

export interface Tab {
  id: string;
  title: string;
  type: 'dashboard' | 'clients' | 'builder' | 'settings' | 'remote-desktop' | 'shell' | 'file-explorer' | 'webcam' | 'audio' | 'keylogger' | 'registry' | 'avnc' | 'client-controls' | 'notes';
  clientId?: string;
}

export type ContextMenuType = 
  | 'remote-desktop' 
  | 'avnc' 
  | 'shell' 
  | 'file-explorer' 
  | 'webcam' 
  | 'audio' 
  | 'keylogger' 
  | 'registry' 
  | 'client-controls' 
  | 'notes' 
  | 'disconnect' 
  | 'delete';

export interface ContextMenuItem {
  id: ContextMenuType;
  label: string;
  icon: string;
  shortcut?: string;
  danger?: boolean;
}

export type SettingsTab = 'general' | 'network' | 'security' | 'builder' | 'history';

export interface ClientControlsTab {
  id: 'system' | 'overlay' | 'audio' | 'scripting';
  label: string;
}
