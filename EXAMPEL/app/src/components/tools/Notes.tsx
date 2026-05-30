import { useState } from 'react';
import { FileText, Save, Clock } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

export default function Notes({ client }: Props) {
  const [notes, setNotes] = useState(
    `Client: ${client.hostname}
HWID: ${client.hwid}
User: ${client.username}
OS: ${client.os}

---

Added: 2024-01-10
Status: Active monitoring

Notes:
- Primary workstation for finance team
- Has access to Q4 reports
- User occasionally works remotely
- Check for suspicious activity during off-hours

TODO:
- [ ] Review file access logs
- [ ] Update client to v2.1.4
- [ ] Verify backup status`
  );

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2">
          <FileText size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            Notes - {client.hostname}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <span className="flex items-center gap-1 text-[10px]" style={{ color: 'var(--text-secondary)' }}>
            <Clock size={10} />
            Last saved: 2m ago
          </span>
          <button
            className="flex items-center gap-1 px-2 py-1 rounded text-[10px] font-medium transition-colors"
            style={{ background: 'var(--accent-dim)', color: 'var(--accent)' }}
          >
            <Save size={10} />
            Save
          </button>
        </div>
      </div>

      {/* Editor */}
      <textarea
        value={notes}
        onChange={(e) => setNotes(e.target.value)}
        className="flex-1 p-4 font-mono text-xs resize-none bg-transparent border-0 outline-none"
        style={{
          color: '#cccccc',
          lineHeight: '1.7',
        }}
      />
    </div>
  );
}
