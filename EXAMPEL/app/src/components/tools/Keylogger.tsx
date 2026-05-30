import { useState } from 'react';
import { Keyboard, Download, Trash2, RefreshCw } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

const mockLogs = `2024-01-15 09:32:15 [INFO] Session started
2024-01-15 09:32:18 [KEY] google.com [ENTER]
2024-01-15 09:32:22 [KEY] how to reset password [ENTER]
2024-01-15 09:32:45 [KEY] [TAB] [TAB] [ENTER]
2024-01-15 09:33:01 [KEY] username@company.com [TAB]
2024-01-15 09:33:05 [KEY] *********** [ENTER]
2024-01-15 09:33:12 [KEY] [CTRL+C]
2024-01-15 09:33:15 [KEY] outlook.office.com [ENTER]
2024-01-15 09:33:28 [KEY] quarterly report 2024 [ENTER]
2024-01-15 09:33:45 [KEY] [CTRL+A] [DELETE]
2024-01-15 09:34:02 [KEY] Q4 Financial Summary [ENTER]
2024-01-15 09:34:10 [KEY] [CTRL+S]
2024-01-15 09:34:15 [KEY] teams.microsoft.com [ENTER]
2024-01-15 09:34:30 [KEY] [CTRL+V] [ENTER]
2024-01-15 09:34:45 [INFO] Window switched: "Excel - Q4 Financial Summary.xlsx"
2024-01-15 09:35:02 [KEY] =SUM(B2:B24) [ENTER]
2024-01-15 09:35:10 [KEY] =AVERAGE(C2:C24) [ENTER]
2024-01-15 09:35:22 [KEY] [CTRL+SHIFT+S]
2024-01-15 09:35:25 [KEY] Q4_Report_Final.xlsx [ENTER]
2024-01-15 09:35:30 [INFO] File saved: Q4_Report_Final.xlsx
2024-01-15 09:36:01 [KEY] [ALT+F4]
2024-01-15 09:36:05 [INFO] Window switched: "Microsoft Teams"
2024-01-15 09:36:12 [KEY] Report is ready [ENTER]
2024-01-15 09:36:15 [KEY] Sending file now [ENTER]
2024-01-15 09:36:45 [INFO] Session idle`;

export default function Keylogger({ client }: Props) {
  const [activeTab, setActiveTab] = useState<'live' | 'offline'>('live');
  const [logs] = useState(mockLogs);

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2">
          <Keyboard size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            {client.hostname}
          </span>
        </div>

        <div className="flex items-center gap-2">
          {(['live', 'offline'] as const).map(tab => (
            <button
              key={tab}
              onClick={() => setActiveTab(tab)}
              className="px-2.5 py-0.5 rounded text-[10px] font-medium uppercase transition-colors"
              style={{
                background: activeTab === tab ? 'var(--accent-dim)' : 'transparent',
                color: activeTab === tab ? 'var(--accent)' : 'var(--text-secondary)',
              }}
            >
              {tab}
            </button>
          ))}

          <div style={{ width: '1px', height: '14px', background: 'var(--border-subtle)' }} />

          <button
            className="flex items-center justify-center w-6 h-6 rounded transition-colors"
            style={{ color: 'var(--text-secondary)' }}
            onMouseEnter={(e) => {
              e.currentTarget.style.background = 'var(--surface-hover)';
              e.currentTarget.style.color = 'var(--accent)';
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.background = 'transparent';
              e.currentTarget.style.color = 'var(--text-secondary)';
            }}
          >
            <RefreshCw size={12} />
          </button>
          <button
            className="flex items-center justify-center w-6 h-6 rounded transition-colors"
            style={{ color: 'var(--text-secondary)' }}
            onMouseEnter={(e) => {
              e.currentTarget.style.background = 'var(--surface-hover)';
              e.currentTarget.style.color = 'var(--accent)';
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.background = 'transparent';
              e.currentTarget.style.color = 'var(--text-secondary)';
            }}
          >
            <Download size={12} />
          </button>
          <button
            className="flex items-center justify-center w-6 h-6 rounded transition-colors"
            style={{ color: 'var(--text-secondary)' }}
            onMouseEnter={(e) => {
              e.currentTarget.style.background = 'rgba(255, 51, 51, 0.15)';
              e.currentTarget.style.color = 'var(--severity-high)';
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.background = 'transparent';
              e.currentTarget.style.color = 'var(--text-secondary)';
            }}
          >
            <Trash2 size={12} />
          </button>
        </div>
      </div>

      {/* Logs */}
      <div
        className="flex-1 overflow-y-auto p-3 font-mono text-xs leading-5"
        style={{ background: '#0c0c0c' }}
      >
        {logs.split('\n').map((line, idx) => {
          const isKey = line.includes('[KEY]');
          const isInfo = line.includes('[INFO]');
          return (
            <div
              key={idx}
              style={{
                color: isKey ? '#cccccc' : isInfo ? 'var(--text-secondary)' : '#888888',
              }}
            >
              {line}
            </div>
          );
        })}
        <div className="mt-2 flex items-center gap-1">
          <span className="w-1.5 h-1.5 rounded-full bg-green-500 pulse-dot" />
          <span className="text-[10px]" style={{ color: 'var(--status-online)' }}>
            Capturing keystrokes...
          </span>
        </div>
      </div>
    </div>
  );
}
