import { useState } from 'react';
import { SlidersHorizontal, Power, Monitor, Volume2, Wallpaper, Play, RotateCcw, Lock, Type } from 'lucide-react';
import type { Client, ClientControlsTab } from '@/types';

interface Props {
  client: Client;
}

const tabs: ClientControlsTab[] = [
  { id: 'system', label: 'System' },
  { id: 'overlay', label: 'Overlay' },
  { id: 'audio', label: 'Audio & Media' },
  { id: 'scripting', label: 'Scripting' },
];

export default function ClientControls({ client }: Props) {
  const [activeTab, setActiveTab] = useState<ClientControlsTab['id']>('system');

  const systemActions = [
    { label: 'Windows Update', icon: Power, desc: 'Trigger Windows Update' },
    { label: 'Toggle Caps Lock', icon: Type, desc: 'Simulate Caps Lock key' },
    { label: 'Reconnect', icon: RotateCcw, desc: 'Force reconnect client' },
    { label: 'Disconnect', icon: Power, desc: 'Terminate connection' },
  ];

  const overlayActions = [
    { label: 'Black Screen', icon: Monitor, desc: 'Overlay black screen' },
    { label: 'Fake Update', icon: RotateCcw, desc: 'Show Windows Update screen' },
    { label: 'BSOD', icon: Monitor, desc: 'Trigger blue screen' },
    { label: 'Rotate Screen', icon: RotateCcw, desc: 'Rotate display 180°' },
    { label: 'Input Lock', icon: Lock, desc: 'Lock keyboard and mouse' },
  ];

  const audioActions = [
    { label: 'Set Volume', icon: Volume2, desc: 'Adjust system volume' },
    { label: 'Change Wallpaper', icon: Wallpaper, desc: 'Set desktop background' },
    { label: 'Play Audio', icon: Play, desc: 'Play sound file' },
  ];

  const scriptingTypes = [
    { label: 'PowerShell', ext: '.ps1' },
    { label: 'CMD', ext: '.bat' },
    { label: 'JavaScript', ext: '.js' },
    { label: 'VBScript', ext: '.vbs' },
  ];

  const [scriptType, setScriptType] = useState('PowerShell');
  const [scriptCode, setScriptCode] = useState('# Enter your PowerShell script here\nGet-Process | Select-Object Name, Id, CPU\n');
  const [scriptOutput, setScriptOutput] = useState('');

  const runScript = () => {
    setScriptOutput(`[${new Date().toLocaleTimeString()}] Script execution started...\n[${new Date().toLocaleTimeString()}] Running ${scriptType} script...\n\nName                           Id         CPU\n----                           --         ---\nsvchost                        384        12.54\nexplorer                       1520       145.83\ncmd                            2848       4.22\npowershell                     3156       78.43\n\n[${new Date().toLocaleTimeString()}] Execution completed successfully`);
  };

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2 mr-4">
          <SlidersHorizontal size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            {client.hostname}
          </span>
        </div>

        <div className="flex items-center gap-1">
          {tabs.map(tab => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              className="px-3 py-1 rounded text-[11px] font-medium transition-colors"
              style={{
                background: activeTab === tab.id ? 'var(--accent-dim)' : 'transparent',
                color: activeTab === tab.id ? 'var(--accent)' : 'var(--text-secondary)',
              }}
            >
              {tab.label}
            </button>
          ))}
        </div>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-auto p-4">
        {activeTab === 'system' && (
          <div className="grid grid-cols-2 gap-3">
            {systemActions.map(action => {
              const Icon = action.icon;
              return (
                <button
                  key={action.label}
                  className="flex items-center gap-3 p-3 rounded transition-colors text-left"
                  style={{
                    background: 'rgba(255,255,255,0.02)',
                    border: '1px solid var(--border-subtle)',
                  }}
                  onMouseEnter={(e) => {
                    e.currentTarget.style.background = 'var(--surface-hover)';
                    e.currentTarget.style.borderColor = 'var(--border-focus)';
                  }}
                  onMouseLeave={(e) => {
                    e.currentTarget.style.background = 'rgba(255,255,255,0.02)';
                    e.currentTarget.style.borderColor = 'var(--border-subtle)';
                  }}
                >
                  <div
                    className="w-9 h-9 rounded flex items-center justify-center"
                    style={{ background: 'var(--accent-dim)' }}
                  >
                    <Icon size={16} style={{ color: 'var(--accent)' }} />
                  </div>
                  <div>
                    <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
                      {action.label}
                    </div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                      {action.desc}
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        )}

        {activeTab === 'overlay' && (
          <div className="grid grid-cols-2 gap-3">
            {overlayActions.map(action => {
              const Icon = action.icon;
              return (
                <button
                  key={action.label}
                  className="flex items-center gap-3 p-3 rounded transition-colors text-left"
                  style={{
                    background: 'rgba(255,255,255,0.02)',
                    border: '1px solid var(--border-subtle)',
                  }}
                  onMouseEnter={(e) => {
                    e.currentTarget.style.background = 'var(--surface-hover)';
                    e.currentTarget.style.borderColor = 'var(--border-focus)';
                  }}
                  onMouseLeave={(e) => {
                    e.currentTarget.style.background = 'rgba(255,255,255,0.02)';
                    e.currentTarget.style.borderColor = 'var(--border-subtle)';
                  }}
                >
                  <div
                    className="w-9 h-9 rounded flex items-center justify-center"
                    style={{ background: 'rgba(255, 51, 51, 0.15)' }}
                  >
                    <Icon size={16} style={{ color: 'var(--severity-high)' }} />
                  </div>
                  <div>
                    <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
                      {action.label}
                    </div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                      {action.desc}
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        )}

        {activeTab === 'audio' && (
          <div className="space-y-4">
            {audioActions.map(action => {
              const Icon = action.icon;
              return (
                <div
                  key={action.label}
                  className="flex items-center justify-between p-3 rounded"
                  style={{
                    background: 'rgba(255,255,255,0.02)',
                    border: '1px solid var(--border-subtle)',
                  }}
                >
                  <div className="flex items-center gap-3">
                    <div
                      className="w-9 h-9 rounded flex items-center justify-center"
                      style={{ background: 'var(--accent-dim)' }}
                    >
                      <Icon size={16} style={{ color: 'var(--accent)' }} />
                    </div>
                    <div>
                      <div className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
                        {action.label}
                      </div>
                      <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                        {action.desc}
                      </div>
                    </div>
                  </div>
                  <button
                    className="px-3 py-1 rounded text-[10px] font-medium transition-colors"
                    style={{
                      background: 'var(--accent-dim)',
                      color: 'var(--accent)',
                    }}
                  >
                    Execute
                  </button>
                </div>
              );
            })}
          </div>
        )}

        {activeTab === 'scripting' && (
          <div className="flex flex-col gap-3 h-full">
            {/* Script type selector */}
            <div className="flex items-center gap-1">
              {scriptingTypes.map(type => (
                <button
                  key={type.label}
                  onClick={() => setScriptType(type.label)}
                  className="px-2.5 py-1 rounded text-[10px] font-medium transition-colors"
                  style={{
                    background: scriptType === type.label ? 'var(--accent-dim)' : 'transparent',
                    color: scriptType === type.label ? 'var(--accent)' : 'var(--text-secondary)',
                  }}
                >
                  {type.label}
                </button>
              ))}
            </div>

            <div className="flex gap-3 flex-1">
              {/* Code editor */}
              <div className="flex-1 flex flex-col">
                <div
                  className="flex items-center justify-between px-2 py-1 rounded-t"
                  style={{ background: 'var(--surface-hover)', borderBottom: '1px solid var(--border-subtle)' }}
                >
                  <span className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                    script{scriptingTypes.find(t => t.label === scriptType)?.ext}
                  </span>
                  <button
                    onClick={runScript}
                    className="flex items-center gap-1 px-2 py-0.5 rounded text-[10px] transition-colors"
                    style={{ background: 'var(--accent-dim)', color: 'var(--accent)' }}
                  >
                    <Play size={10} />
                    Run
                  </button>
                </div>
                <textarea
                  value={scriptCode}
                  onChange={(e) => setScriptCode(e.target.value)}
                  className="flex-1 p-3 font-mono text-xs rounded-b resize-none bg-transparent border"
                  style={{
                    borderColor: 'var(--border-subtle)',
                    color: '#cccccc',
                    background: '#0c0c0c',
                    lineHeight: '1.6',
                  }}
                />
              </div>

              {/* Output */}
              <div className="w-1/2 flex flex-col">
                <div
                  className="px-2 py-1 rounded-t"
                  style={{ background: 'var(--surface-hover)', borderBottom: '1px solid var(--border-subtle)' }}
                >
                  <span className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                    Output
                  </span>
                </div>
                <div
                  className="flex-1 p-3 font-mono text-xs rounded-b overflow-auto whitespace-pre-wrap"
                  style={{
                    background: '#0c0c0c',
                    color: 'var(--status-online)',
                    border: '1px solid var(--border-subtle)',
                    borderTop: 'none',
                  }}
                >
                  {scriptOutput || 'Run a script to see output...'}
                </div>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
