import { useState } from 'react';
import { Wrench, Hammer, Download, FileCode } from 'lucide-react';
import { mockBuildLogs } from '@/data/mockData';

export default function Builder() {
  const [ip, setIp] = useState('192.168.1.100');
  const [port, setPort] = useState('8080');
  const [sleepInterval, setSleepInterval] = useState('5000');
  const [targetOS, setTargetOS] = useState<'windows' | 'linux' | 'macos'>('windows');
  const [buildType, setBuildType] = useState<'stub' | 'full'>('full');
  const [spoofMetadata, setSpoofMetadata] = useState(true);
  const [filename, setFilename] = useState('client_build');
  const [building, setBuilding] = useState(false);
  const [logs, setLogs] = useState(mockBuildLogs);

  const startBuild = () => {
    setBuilding(true);
    setLogs([
      { timestamp: new Date().toLocaleTimeString(), message: '[INFO] Build started...', type: 'info' as const },
      { timestamp: new Date().toLocaleTimeString(), message: `[INFO] C2: ${ip}:${port}`, type: 'info' as const },
    ]);

    let step = 0;
    const steps = [
      { msg: '[INFO] Validating configuration...', type: 'info' as const },
      { msg: '[SUCCESS] Configuration valid', type: 'success' as const },
      { msg: `[INFO] Target: ${targetOS}`, type: 'info' as const },
      { msg: `[INFO] Build type: ${buildType}`, type: 'info' as const },
      { msg: '[INFO] Compiling modules...', type: 'info' as const },
      { msg: '[SUCCESS] Core module compiled (18KB)', type: 'success' as const },
      { msg: '[INFO] Packing resources...', type: 'info' as const },
      { msg: '[SUCCESS] Resources packed', type: 'success' as const },
      { msg: '[WARN] Applying obfuscation layer 1...', type: 'warn' as const },
      { msg: '[SUCCESS] Obfuscation complete', type: 'success' as const },
      { msg: '[INFO] Generating executable...', type: 'info' as const },
      { msg: `[SUCCESS] Build complete: ${filename}.exe (184KB)`, type: 'success' as const },
      { msg: `[INFO] Output: /builds/${filename}.exe`, type: 'info' as const },
    ];

    const interval = setInterval(() => {
      if (step >= steps.length) {
        clearInterval(interval);
        setBuilding(false);
        return;
      }
      setLogs(prev => [...prev, { timestamp: new Date().toLocaleTimeString(), message: steps[step].msg, type: steps[step].type }]);
      step++;
    }, 600);
  };

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <Wrench size={13} style={{ color: 'var(--accent)' }} className="mr-2" />
        <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
          Client Builder
        </span>
      </div>

      <div className="flex-1 flex overflow-hidden">
        {/* Config panel */}
        <div
          className="w-80 p-4 overflow-auto border-r"
          style={{ borderColor: 'var(--border-subtle)' }}
        >
          <h3 className="text-[10px] font-semibold uppercase tracking-wider mb-3" style={{ color: 'var(--text-secondary)' }}>
            Connection
          </h3>

          <div className="space-y-3 mb-5">
            <div>
              <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                IP / DNS
              </label>
              <input
                type="text"
                value={ip}
                onChange={(e) => setIp(e.target.value)}
                className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
              />
            </div>

            <div>
              <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                Port
              </label>
              <input
                type="number"
                value={port}
                onChange={(e) => setPort(e.target.value)}
                className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
              />
            </div>

            <div>
              <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                Sleep Interval (ms)
              </label>
              <input
                type="number"
                value={sleepInterval}
                onChange={(e) => setSleepInterval(e.target.value)}
                className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
              />
            </div>
          </div>

          <h3 className="text-[10px] font-semibold uppercase tracking-wider mb-3" style={{ color: 'var(--text-secondary)' }}>
            Build Options
          </h3>

          <div className="space-y-3 mb-5">
            <div>
              <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                Target OS
              </label>
              <div className="flex gap-1">
                {(['windows', 'linux', 'macos'] as const).map(os => (
                  <button
                    key={os}
                    onClick={() => setTargetOS(os)}
                    className="flex-1 px-2 py-1 rounded text-[10px] font-medium capitalize transition-colors"
                    style={{
                      background: targetOS === os ? 'var(--accent-dim)' : 'transparent',
                      color: targetOS === os ? 'var(--accent)' : 'var(--text-secondary)',
                      border: '1px solid',
                      borderColor: targetOS === os ? 'var(--accent)' : 'var(--border-subtle)',
                    }}
                  >
                    {os}
                  </button>
                ))}
              </div>
            </div>

            <div>
              <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                Build Type
              </label>
              <div className="flex gap-1">
                {(['stub', 'full'] as const).map(type => (
                  <button
                    key={type}
                    onClick={() => setBuildType(type)}
                    className="flex-1 px-2 py-1 rounded text-[10px] font-medium capitalize transition-colors"
                    style={{
                      background: buildType === type ? 'var(--accent-dim)' : 'transparent',
                      color: buildType === type ? 'var(--accent)' : 'var(--text-secondary)',
                      border: '1px solid',
                      borderColor: buildType === type ? 'var(--accent)' : 'var(--border-subtle)',
                    }}
                  >
                    {type}
                  </button>
                ))}
              </div>
            </div>

            <div>
              <label className="text-[10px] uppercase tracking-wide block mb-1" style={{ color: 'var(--text-secondary)' }}>
                Output Filename
              </label>
              <input
                type="text"
                value={filename}
                onChange={(e) => setFilename(e.target.value)}
                className="w-full px-2 py-1.5 rounded text-[11px] font-mono bg-transparent border"
                style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-primary)' }}
              />
            </div>

            <label className="flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={spoofMetadata}
                onChange={(e) => setSpoofMetadata(e.target.checked)}
                className="custom-checkbox"
              />
              <span className="text-[11px]" style={{ color: 'var(--text-primary)' }}>
                Spoof file metadata
              </span>
            </label>
          </div>

          <button
            onClick={startBuild}
            disabled={building}
            className="w-full flex items-center justify-center gap-2 py-2 rounded text-xs font-medium transition-all"
            style={{
              background: building ? 'var(--surface-hover)' : 'var(--accent)',
              color: building ? 'var(--text-secondary)' : '#000',
              opacity: building ? 0.7 : 1,
            }}
          >
            {building ? (
              <>
                <Hammer size={14} className="animate-pulse" />
                Building...
              </>
            ) : (
              <>
                <Hammer size={14} />
                Compile
              </>
            )}
          </button>

          {!building && logs.length > 2 && (
            <button
              className="w-full flex items-center justify-center gap-2 py-2 mt-2 rounded text-xs font-medium transition-all"
              style={{
                background: 'var(--accent-dim)',
                color: 'var(--accent)',
              }}
            >
              <Download size={14} />
              Download Build
            </button>
          )}
        </div>

        {/* Build logs */}
        <div className="flex-1 flex flex-col overflow-hidden">
          <div
            className="flex items-center gap-2 px-3 py-2"
            style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
          >
            <FileCode size={12} style={{ color: 'var(--accent)' }} />
            <span className="text-[10px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-secondary)' }}>
              Build Log
            </span>
          </div>

          <div
            className="flex-1 overflow-y-auto p-3 font-mono text-xs leading-5"
            style={{ background: '#0c0c0c' }}
          >
            {logs.map((log, idx) => (
              <div key={idx}>
                <span style={{ color: 'var(--text-secondary)' }}>[{log.timestamp}]</span>{' '}
                <span
                  style={{
                    color:
                      log.type === 'success'
                        ? 'var(--status-online)'
                        : log.type === 'error'
                          ? 'var(--severity-high)'
                          : log.type === 'warn'
                            ? 'var(--severity-medium)'
                            : 'var(--text-secondary)',
                  }}
                >
                  {log.message}
                </span>
              </div>
            ))}
            {building && (
              <div className="flex items-center gap-1 mt-1">
                <span className="w-1.5 h-1.5 rounded-full bg-green-500 pulse-dot" />
                <span className="text-[10px]" style={{ color: 'var(--status-online)' }}>
                  Building...
                </span>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
