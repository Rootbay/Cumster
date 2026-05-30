import { useState, useEffect, useRef } from 'react';
import { Volume2, VolumeX, Mic, Headphones, Play, Square } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

export default function AudioStream({ client }: Props) {
  const [streaming, setStreaming] = useState(false);
  const [source, setSource] = useState<'microphone' | 'system'>('microphone');
  const [volume, setVolume] = useState(75);
  const [visualizerData, setVisualizerData] = useState<number[]>(new Array(48).fill(0));
  const intervalRef = useRef<ReturnType<typeof setInterval> | null>(null);

  useEffect(() => {
    if (streaming) {
      intervalRef.current = setInterval(() => {
        setVisualizerData(
          Array.from({ length: 48 }, () =>
            Math.random() * (source === 'microphone' ? 80 : 60)
          )
        );
      }, 80);
    } else {
      setVisualizerData(new Array(48).fill(0));
    }
    return () => {
      if (intervalRef.current) clearInterval(intervalRef.current);
    };
  }, [streaming, source]);

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2">
          <Volume2 size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            {client.hostname}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <div className="flex items-center gap-1">
            {(['microphone', 'system'] as const).map(type => (
              <button
                key={type}
                onClick={() => setSource(type)}
                className="flex items-center gap-1 px-2 py-0.5 rounded text-[10px] font-medium transition-colors"
                style={{
                  background: source === type ? 'var(--accent-dim)' : 'transparent',
                  color: source === type ? 'var(--accent)' : 'var(--text-secondary)',
                }}
              >
                {type === 'microphone' ? <Mic size={11} /> : <Headphones size={11} />}
                {type === 'microphone' ? 'Microphone' : 'System Audio'}
              </button>
            ))}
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
            {streaming ? 'Stop' : 'Listen'}
          </button>
        </div>
      </div>

      {/* Visualizer */}
      <div className="flex-1 flex flex-col items-center justify-center p-6 gap-6" style={{ background: '#0a0a0f' }}>
        {/* Audio visualizer bars */}
        <div className="flex items-end gap-0.5 h-32">
          {visualizerData.map((height, idx) => (
            <div
              key={idx}
              className="w-1.5 rounded-t transition-all duration-75"
              style={{
                height: `${Math.max(height, 2)}%`,
                background: height > 60
                  ? 'var(--accent)'
                  : height > 30
                    ? 'rgba(255, 123, 36, 0.6)'
                    : 'rgba(255, 255, 255, 0.15)',
              }}
            />
          ))}
        </div>

        {/* Volume control */}
        <div className="flex items-center gap-3 w-64">
          <button onClick={() => setVolume(0)} style={{ color: 'var(--text-secondary)' }}>
            {volume === 0 ? <VolumeX size={14} /> : <Volume2 size={14} />}
          </button>
          <input
            type="range"
            min="0"
            max="100"
            value={volume}
            onChange={(e) => setVolume(Number(e.target.value))}
            className="flex-1 h-1 rounded-full appearance-none cursor-pointer"
            style={{
              background: `linear-gradient(to right, var(--accent) 0%, var(--accent) ${volume}%, rgba(255,255,255,0.1) ${volume}%, rgba(255,255,255,0.1) 100%)`,
            }}
          />
          <span className="font-mono text-[10px] w-6 text-right" style={{ color: 'var(--text-secondary)' }}>
            {volume}
          </span>
        </div>

        {/* Status */}
        <div className="flex items-center gap-2">
          <span
            className={`w-2 h-2 rounded-full ${streaming ? 'pulse-dot' : ''}`}
            style={{ background: streaming ? 'var(--status-online)' : 'var(--status-offline)' }}
          />
          <span className="text-[11px]" style={{ color: 'var(--text-secondary)' }}>
            {streaming ? `Listening to ${source}...` : 'Stream inactive'}
          </span>
        </div>
      </div>
    </div>
  );
}
