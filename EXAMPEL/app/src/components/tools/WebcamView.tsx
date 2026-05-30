import { useState } from 'react';
import { Video, Camera, StopCircle } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

export default function WebcamView({ client }: Props) {
  const [streaming, setStreaming] = useState(false);
  const [camera, setCamera] = useState('0');
  const [fps, setFps] = useState('30');

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2">
          <Video size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            {client.hostname}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <select
            value={camera}
            onChange={(e) => setCamera(e.target.value)}
            className="bg-transparent text-[10px] px-2 py-1 rounded border"
            style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
          >
            <option value="0">Camera 0 (Integrated)</option>
            <option value="1">Camera 1 (USB)</option>
          </select>

          <select
            value={fps}
            onChange={(e) => setFps(e.target.value)}
            className="bg-transparent text-[10px] px-2 py-1 rounded border"
            style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
          >
            <option value="15">15 FPS</option>
            <option value="30">30 FPS</option>
            <option value="60">60 FPS</option>
          </select>

          <button
            onClick={() => setStreaming(!streaming)}
            className="flex items-center gap-1.5 px-3 py-1 rounded text-[10px] font-medium transition-colors"
            style={{
              background: streaming ? 'rgba(255, 51, 51, 0.15)' : 'var(--accent-dim)',
              color: streaming ? 'var(--severity-high)' : 'var(--accent)',
            }}
          >
            {streaming ? <StopCircle size={12} /> : <Camera size={12} />}
            {streaming ? 'Stop' : 'Start'}
          </button>
        </div>
      </div>

      {/* Stream viewport */}
      <div className="flex-1 flex items-center justify-center p-4" style={{ background: '#0a0a0f' }}>
        <div
          className="relative rounded overflow-hidden flex items-center justify-center"
          style={{
            width: '640px',
            height: '480px',
            background: '#111118',
            border: '1px solid var(--border-subtle)',
          }}
        >
          {streaming ? (
            <>
              {/* Simulated video feed */}
              <div
                className="absolute inset-0"
                style={{
                  background: 'linear-gradient(135deg, #1a1a2e 0%, #16213e 50%, #1a1a2e 100%)',
                }}
              >
                {/* Simulated room scene */}
                <div className="absolute inset-0" style={{ background: 'linear-gradient(180deg, #2a2a3e 0%, #1e1e2f 40%, #181825 100%)' }}>
                  {/* Desk */}
                  <div className="absolute bottom-0 left-0 right-0 h-1/3" style={{ background: '#252535' }} />
                  {/* Monitor glow */}
                  <div
                    className="absolute top-1/3 left-1/2 -translate-x-1/2 w-48 h-32 rounded"
                    style={{
                      background: 'radial-gradient(ellipse, rgba(100, 150, 255, 0.3) 0%, transparent 70%)',
                    }}
                  />
                  {/* Person silhouette */}
                  <div
                    className="absolute bottom-1/3 left-1/2 -translate-x-1/2 w-20 h-28 rounded-t-full"
                    style={{ background: 'linear-gradient(180deg, #3a3a4e 0%, #2a2a3e 100%)' }}
                  />
                </div>

                {/* Overlay info */}
                <div className="absolute top-2 left-2 flex items-center gap-2">
                  <span className="w-2 h-2 rounded-full bg-red-500 animate-pulse" />
                  <span className="text-[10px] font-mono" style={{ color: 'rgba(255,255,255,0.7)' }}>
                    REC • {fps} FPS
                  </span>
                </div>

                <div className="absolute bottom-2 right-2">
                  <span className="text-[10px] font-mono" style={{ color: 'rgba(255,255,255,0.5)' }}>
                    640x480
                  </span>
                </div>
              </div>
            </>
          ) : (
            <div className="flex flex-col items-center gap-2">
              <Camera size={32} style={{ color: 'var(--text-secondary)', opacity: 0.3 }} />
              <span className="text-xs" style={{ color: 'var(--text-secondary)' }}>
                Camera stream not active
              </span>
              <span className="text-[10px]" style={{ color: 'var(--text-secondary)', opacity: 0.6 }}>
                Click Start to begin streaming
              </span>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
