import { useState } from 'react';
import { Monitor, Mouse, Keyboard, Maximize, Settings, Volume2, VolumeX } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

export default function RemoteDesktop({ client }: Props) {
  const [quality, setQuality] = useState('high');
  const [audioEnabled, setAudioEnabled] = useState(true);
  const [fullscreen, setFullscreen] = useState(false);

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-3">
          <Monitor size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            {client.hostname}
          </span>
          <span className="font-mono text-[10px]" style={{ color: 'var(--text-secondary)' }}>
            {client.ip}
          </span>
        </div>

        <div className="flex items-center gap-2">
          {/* Quality selector */}
          <div className="flex items-center gap-1">
            {['low', 'medium', 'high'].map(q => (
              <button
                key={q}
                onClick={() => setQuality(q)}
                className="px-2 py-0.5 rounded text-[10px] font-medium uppercase transition-colors"
                style={{
                  background: quality === q ? 'var(--accent-dim)' : 'transparent',
                  color: quality === q ? 'var(--accent)' : 'var(--text-secondary)',
                }}
              >
                {q}
              </button>
            ))}
          </div>

          <div style={{ width: '1px', height: '14px', background: 'var(--border-subtle)' }} />

          <button
            onClick={() => setAudioEnabled(!audioEnabled)}
            className="flex items-center justify-center w-6 h-6 rounded transition-colors"
            style={{ color: audioEnabled ? 'var(--accent)' : 'var(--text-secondary)' }}
          >
            {audioEnabled ? <Volume2 size={13} /> : <VolumeX size={13} />}
          </button>

          <button
            onClick={() => setFullscreen(!fullscreen)}
            className="flex items-center justify-center w-6 h-6 rounded transition-colors"
            style={{ color: fullscreen ? 'var(--accent)' : 'var(--text-secondary)' }}
          >
            <Maximize size={13} />
          </button>

          <button
            className="flex items-center justify-center w-6 h-6 rounded transition-colors"
            style={{ color: 'var(--text-secondary)' }}
          >
            <Settings size={13} />
          </button>
        </div>
      </div>

      {/* Desktop Viewport */}
      <div className="flex-1 flex items-center justify-center p-4" style={{ background: '#0a0a0f' }}>
        <div
          className="relative rounded overflow-hidden"
          style={{
            width: fullscreen ? '100%' : '85%',
            height: fullscreen ? '100%' : '85%',
            background: 'linear-gradient(135deg, #1a1a2e 0%, #16213e 50%, #0f3460 100%)',
            border: '1px solid var(--border-subtle)',
          }}
        >
          {/* Simulated desktop */}
          <div className="absolute inset-0" style={{ background: 'linear-gradient(180deg, #0d1b2a 0%, #1b2838 100%)' }}>
            {/* Taskbar */}
            <div
              className="absolute bottom-0 left-0 right-0 h-8 flex items-center px-2 gap-1"
              style={{ background: 'rgba(20, 30, 48, 0.95)', borderTop: '1px solid rgba(255,255,255,0.05)' }}
            >
              <div className="w-5 h-5 rounded flex items-center justify-center" style={{ background: 'var(--accent)' }}>
                <span className="text-[8px] font-bold text-white">W</span>
              </div>
              {['File Explorer', 'Chrome', 'VS Code', 'Teams'].map(app => (
                <div
                  key={app}
                  className="px-2 py-0.5 rounded text-[9px]"
                  style={{ background: 'rgba(255,255,255,0.05)', color: '#ccc' }}
                >
                  {app}
                </div>
              ))}
            </div>

            {/* Desktop icons */}
            <div className="p-3 grid grid-cols-1 gap-2 w-16">
              {['This PC', 'Documents', 'Network'].map(icon => (
                <div key={icon} className="flex flex-col items-center gap-0.5 p-1 rounded">
                  <div className="w-6 h-6 rounded" style={{ background: 'rgba(255,255,255,0.08)' }} />
                  <span className="text-[7px]" style={{ color: '#ccc' }}>{icon}</span>
                </div>
              ))}
            </div>
          </div>

          {/* Overlay controls hint */}
          <div
            className="absolute bottom-10 left-1/2 -translate-x-1/2 flex items-center gap-3 px-3 py-1.5 rounded-full"
            style={{ background: 'rgba(0,0,0,0.7)', backdropFilter: 'blur(8px)' }}
          >
            <Mouse size={11} style={{ color: 'var(--text-secondary)' }} />
            <span className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>Mouse control active</span>
            <Keyboard size={11} style={{ color: 'var(--text-secondary)' }} />
            <span className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>Keyboard active</span>
          </div>
        </div>
      </div>

      {/* Status bar */}
      <div
        className="flex items-center justify-between px-3 py-1.5"
        style={{ borderTop: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-3">
          <span className="font-mono text-[10px]" style={{ color: 'var(--status-online)' }}>
            ● Connected
          </span>
          <span className="font-mono text-[10px]" style={{ color: 'var(--text-secondary)' }}>
            1920x1080 @ 60fps
          </span>
        </div>
        <span className="font-mono text-[10px]" style={{ color: 'var(--text-secondary)' }}>
          Latency: {client.ping}ms
        </span>
      </div>
    </div>
  );
}
