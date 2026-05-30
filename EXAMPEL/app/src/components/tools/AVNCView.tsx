import { useState } from 'react';
import { Cast, Play, Square } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

export default function AVNCView({ client }: Props) {
  const [streaming, setStreaming] = useState(false);
  const [quality, setQuality] = useState(80);
  const [preset, setPreset] = useState('balanced');
  const [exePath, setExePath] = useState('C:\\Windows\\System32\\notepad.exe');

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2">
          <Cast size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            AVNC - {client.hostname}
          </span>
        </div>

        <button
          onClick={() => setStreaming(!streaming)}
          className="flex items-center gap-1.5 px-3 py-1 rounded text-[10px] font-medium transition-colors"
          style={{
            background: streaming ? 'rgba(255, 51, 51, 0.15)' : 'var(--accent-dim)',
            color: streaming ? 'var(--severity-high)' : 'var(--accent)',
          }}
        >
          {streaming ? <Square size={10} /> : <Play size={10} />}
          {streaming ? 'Stop' : 'Start'}
        </button>
      </div>

      <div className="flex-1 flex overflow-hidden">
        {/* Config panel */}
        <div
          className="w-72 p-4 overflow-auto border-r"
          style={{ borderColor: 'var(--border-subtle)' }}
        >
          <div className="mb-4">
            <label className="text-[10px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
              Application
            </label>
            <input
              type="text"
              value={exePath}
              onChange={(e) => setExePath(e.target.value)}
              className="w-full mt-1 px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
              style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
            />
          </div>

          <div className="mb-4">
            <label className="text-[10px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
              Preset
            </label>
            <div className="flex flex-col gap-1 mt-1">
              {['performance', 'balanced', 'quality'].map(p => (
                <button
                  key={p}
                  onClick={() => setPreset(p)}
                  className="px-2 py-1.5 rounded text-[11px] text-left transition-colors capitalize"
                  style={{
                    background: preset === p ? 'var(--accent-dim)' : 'transparent',
                    color: preset === p ? 'var(--accent)' : 'var(--text-primary)',
                  }}
                >
                  {p}
                </button>
              ))}
            </div>
          </div>

          <div className="mb-4">
            <label className="text-[10px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
              Quality
            </label>
            <div className="flex items-center gap-2 mt-1">
              <input
                type="range"
                min="10"
                max="100"
                value={quality}
                onChange={(e) => setQuality(Number(e.target.value))}
                className="flex-1 h-1 rounded-full appearance-none"
                style={{
                  background: `linear-gradient(to right, var(--accent) 0%, var(--accent) ${quality}%, rgba(255,255,255,0.1) ${quality}%)`,
                }}
              />
              <span className="font-mono text-[10px] w-6" style={{ color: 'var(--text-secondary)' }}>
                {quality}
              </span>
            </div>
          </div>

          <div className="mb-4">
            <label className="text-[10px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
              Stream Settings
            </label>
            <div className="mt-1 space-y-1">
              {[
                { label: 'Hardware acceleration', checked: true },
                { label: 'Cursor capture', checked: true },
                { label: 'Audio capture', checked: false },
              ].map(setting => (
                <label key={setting.label} className="flex items-center gap-2 py-1 cursor-pointer">
                  <input
                    type="checkbox"
                    defaultChecked={setting.checked}
                    className="custom-checkbox"
                  />
                  <span className="text-[11px]" style={{ color: 'var(--text-primary)' }}>
                    {setting.label}
                  </span>
                </label>
              ))}
            </div>
          </div>
        </div>

        {/* Stream viewport */}
        <div className="flex-1 flex items-center justify-center p-4" style={{ background: '#0a0a0f' }}>
          <div
            className="relative rounded overflow-hidden flex items-center justify-center"
            style={{
              width: '85%',
              height: '85%',
              background: '#111118',
              border: '1px solid var(--border-subtle)',
            }}
          >
            {streaming ? (
              <div className="absolute inset-0" style={{ background: 'linear-gradient(135deg, #1a1a2e 0%, #16213e 100%)' }}>
                {/* Simulated app window */}
                <div className="absolute top-4 left-4 right-4 bottom-4 rounded border" style={{ borderColor: 'var(--border-subtle)', background: '#1a1a2e' }}>
                  {/* Title bar */}
                  <div
                    className="h-7 flex items-center px-2 gap-1"
                    style={{ background: 'rgba(255,255,255,0.05)', borderBottom: '1px solid var(--border-subtle)' }}
                  >
                    <div className="w-2.5 h-2.5 rounded-full bg-red-500/60" />
                    <div className="w-2.5 h-2.5 rounded-full bg-yellow-500/60" />
                    <div className="w-2.5 h-2.5 rounded-full bg-green-500/60" />
                    <span className="ml-2 text-[9px]" style={{ color: 'var(--text-secondary)' }}>
                      {exePath.split('\\').pop()}
                    </span>
                  </div>
                  {/* Content */}
                  <div className="p-3">
                    <div className="w-3/4 h-3 rounded mb-2" style={{ background: 'rgba(255,255,255,0.05)' }} />
                    <div className="w-1/2 h-3 rounded mb-3" style={{ background: 'rgba(255,255,255,0.03)' }} />
                    <div className="space-y-1.5">
                      {Array.from({ length: 8 }).map((_, i) => (
                        <div
                          key={i}
                          className="h-2 rounded"
                          style={{
                            width: `${60 + Math.random() * 40}%`,
                            background: 'rgba(255,255,255,0.04)',
                          }}
                        />
                      ))}
                    </div>
                  </div>
                </div>

                <div className="absolute top-2 left-2 flex items-center gap-2">
                  <span className="w-2 h-2 rounded-full bg-red-500 animate-pulse" />
                  <span className="text-[10px] font-mono" style={{ color: 'rgba(255,255,255,0.7)' }}>
                    LIVE • {quality}%
                  </span>
                </div>
              </div>
            ) : (
              <div className="flex flex-col items-center gap-2">
                <Cast size={32} style={{ color: 'var(--text-secondary)', opacity: 0.3 }} />
                <span className="text-xs" style={{ color: 'var(--text-secondary)' }}>
                  Stream not active
                </span>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
