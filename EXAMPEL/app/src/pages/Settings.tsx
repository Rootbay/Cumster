import { useState } from 'react';
import { Settings, Shield, Globe, Palette, History, Wrench } from 'lucide-react';
import type { SettingsTab } from '@/types';

const tabs: { id: SettingsTab; label: string; icon: React.ElementType }[] = [
  { id: 'general', label: 'General', icon: Palette },
  { id: 'network', label: 'Network', icon: Globe },
  { id: 'security', label: 'Security', icon: Shield },
  { id: 'builder', label: 'Builder', icon: Wrench },
  { id: 'history', label: 'History', icon: History },
];

export default function SettingsPage() {
  const [activeTab, setActiveTab] = useState<SettingsTab>('general');
  const [theme, setTheme] = useState('dark');
  const [animations, setAnimations] = useState(true);
  const [compactMode, setCompactMode] = useState(false);
  const [listenerPort, setListenerPort] = useState('8080');
  const [wsEnabled, setWsEnabled] = useState(true);
  const [mfaEnabled, setMfaEnabled] = useState(false);
  const [notifications, setNotifications] = useState(true);
  const [defaultPort, setDefaultPort] = useState('8080');

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <Settings size={13} style={{ color: 'var(--accent)' }} className="mr-2" />
        <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
          Settings
        </span>
      </div>

      <div className="flex-1 flex overflow-hidden">
        {/* Settings sidebar */}
        <div
          className="w-48 py-2 border-r"
          style={{ borderColor: 'var(--border-subtle)' }}
        >
          {tabs.map(tab => {
            const Icon = tab.icon;
            return (
              <button
                key={tab.id}
                onClick={() => setActiveTab(tab.id)}
                className="w-full flex items-center gap-2.5 px-3 py-2 text-left transition-colors"
                style={{
                  background: activeTab === tab.id ? 'var(--accent-dim)' : 'transparent',
                  color: activeTab === tab.id ? 'var(--accent)' : 'var(--text-primary)',
                }}
              >
                <Icon size={14} />
                <span className="text-xs">{tab.label}</span>
              </button>
            );
          })}
        </div>

        {/* Settings content */}
        <div className="flex-1 overflow-auto p-5">
          {activeTab === 'general' && (
            <div className="max-w-lg space-y-5">
              <h3 className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
                Appearance
              </h3>

              <div className="space-y-3">
                <div className="flex items-center justify-between py-2">
                  <div>
                    <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>Theme</div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>Select application theme</div>
                  </div>
                  <div className="flex gap-1">
                    {['dark', 'light'].map(t => (
                      <button
                        key={t}
                        onClick={() => setTheme(t)}
                        className="px-3 py-1 rounded text-[10px] font-medium capitalize transition-colors"
                        style={{
                          background: theme === t ? 'var(--accent-dim)' : 'transparent',
                          color: theme === t ? 'var(--accent)' : 'var(--text-secondary)',
                          border: '1px solid',
                          borderColor: theme === t ? 'var(--accent)' : 'var(--border-subtle)',
                        }}
                      >
                        {t}
                      </button>
                    ))}
                  </div>
                </div>

                <div style={{ height: '1px', background: 'var(--border-subtle)' }} />

                <div className="flex items-center justify-between py-2">
                  <div>
                    <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>Animations</div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>Enable UI animations</div>
                  </div>
                  <ToggleSwitch checked={animations} onChange={setAnimations} />
                </div>

                <div style={{ height: '1px', background: 'var(--border-subtle)' }} />

                <div className="flex items-center justify-between py-2">
                  <div>
                    <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>Compact Mode</div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>Reduce spacing for more content</div>
                  </div>
                  <ToggleSwitch checked={compactMode} onChange={setCompactMode} />
                </div>
              </div>
            </div>
          )}

          {activeTab === 'network' && (
            <div className="max-w-lg space-y-5">
              <h3 className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
                Network Configuration
              </h3>

              <div className="space-y-4">
                <div>
                  <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                    Listener Port
                  </label>
                  <input
                    type="number"
                    value={listenerPort}
                    onChange={(e) => setListenerPort(e.target.value)}
                    className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                    style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
                  />
                </div>

                <div className="flex items-center justify-between py-2">
                  <div>
                    <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>WebSocket</div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>Enable WebSocket connections</div>
                  </div>
                  <ToggleSwitch checked={wsEnabled} onChange={setWsEnabled} />
                </div>

                <div>
                  <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                    WebSocket Port
                  </label>
                  <input
                    type="number"
                    defaultValue="8443"
                    className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                    style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
                  />
                </div>
              </div>
            </div>
          )}

          {activeTab === 'security' && (
            <div className="max-w-lg space-y-5">
              <h3 className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
                Security Settings
              </h3>

              <div className="space-y-4">
                <div className="flex items-center justify-between py-2">
                  <div>
                    <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>Two-Factor Authentication</div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>Require 2FA for login</div>
                  </div>
                  <ToggleSwitch checked={mfaEnabled} onChange={setMfaEnabled} />
                </div>

                <div style={{ height: '1px', background: 'var(--border-subtle)' }} />

                <div className="flex items-center justify-between py-2">
                  <div>
                    <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>Notifications</div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>Alert on security events</div>
                  </div>
                  <ToggleSwitch checked={notifications} onChange={setNotifications} />
                </div>

                <div style={{ height: '1px', background: 'var(--border-subtle)' }} />

                <div>
                  <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                    Session Timeout (minutes)
                  </label>
                  <input
                    type="number"
                    defaultValue="30"
                    className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                    style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
                  />
                </div>
              </div>
            </div>
          )}

          {activeTab === 'builder' && (
            <div className="max-w-lg space-y-5">
              <h3 className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
                Builder Defaults
              </h3>

              <div className="space-y-4">
                <div>
                  <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                    Default Port
                  </label>
                  <input
                    type="number"
                    value={defaultPort}
                    onChange={(e) => setDefaultPort(e.target.value)}
                    className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                    style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
                  />
                </div>

                <div>
                  <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                    Default Target OS
                  </label>
                  <select
                    className="w-full px-2 py-1.5 rounded text-[11px] bg-transparent border"
                    style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
                  >
                    <option>Windows</option>
                    <option>Linux</option>
                    <option>macOS</option>
                  </select>
                </div>

                <div>
                  <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                    Build Output Folder
                  </label>
                  <input
                    type="text"
                    defaultValue="/builds/"
                    className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                    style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
                  />
                </div>
              </div>
            </div>
          )}

          {activeTab === 'history' && (
            <div className="max-w-2xl">
              <h3 className="text-[11px] font-semibold uppercase tracking-wider mb-3" style={{ color: 'var(--text-secondary)' }}>
                Connection Logs
              </h3>

              <div className="space-y-1">
                {[
                  { time: '2024-01-15 09:32:14', event: 'Build #142 completed', type: 'build' },
                  { time: '2024-01-15 09:28:45', event: 'Client DESKTOP-ADMIN01 connected', type: 'connect' },
                  { time: '2024-01-15 09:25:01', event: 'Shell session opened on SERVER-DC01', type: 'action' },
                  { time: '2024-01-15 09:20:33', event: 'LAPTOP-DEV03 registered (new client)', type: 'connect' },
                  { time: '2024-01-15 09:15:18', event: 'Build #141 started', type: 'build' },
                  { time: '2024-01-15 09:10:52', event: 'User login from 192.168.1.45', type: 'auth' },
                  { time: '2024-01-15 08:58:22', event: 'UBUNTU-DEV disconnected (timeout)', type: 'disconnect' },
                  { time: '2024-01-15 08:45:10', event: 'Settings updated: listener port', type: 'config' },
                ].map((log, idx) => {
                  const colors: Record<string, string> = {
                    build: 'var(--accent)',
                    connect: 'var(--status-online)',
                    disconnect: 'var(--status-offline)',
                    action: 'var(--severity-medium)',
                    auth: 'var(--text-primary)',
                    config: 'var(--text-secondary)',
                  };
                  return (
                    <div
                      key={idx}
                      className="flex items-center gap-3 px-2 py-1.5 rounded"
                      style={{ borderBottom: '1px solid var(--border-subtle)' }}
                    >
                      <span className="font-mono text-[10px] flex-shrink-0 w-28" style={{ color: 'var(--text-secondary)' }}>
                        {log.time}
                      </span>
                      <span
                        className="text-[10px] px-1.5 py-0.5 rounded flex-shrink-0"
                        style={{ background: colors[log.type] + '20', color: colors[log.type] }}
                      >
                        {log.type}
                      </span>
                      <span className="text-[11px]" style={{ color: 'var(--text-primary)' }}>
                        {log.event}
                      </span>
                    </div>
                  );
                })}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

function ToggleSwitch({ checked, onChange }: { checked: boolean; onChange: (v: boolean) => void }) {
  return (
    <button
      onClick={() => onChange(!checked)}
      className="relative w-8 h-4 rounded-full transition-colors"
      style={{ background: checked ? 'var(--accent)' : 'var(--surface-hover)' }}
    >
      <div
        className="absolute top-0.5 w-3 h-3 rounded-full bg-white transition-transform"
        style={{ left: checked ? '18px' : '2px' }}
      />
    </button>
  );
}
