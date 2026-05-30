import { mockClients } from '@/data/mockData';

export default function TopBar() {
  const totalClients = mockClients.length;
  const onlineClients = mockClients.filter(c => c.status === 'online').length;
  const offlineClients = mockClients.filter(c => c.status === 'offline').length;

  return (
    <div
      className="h-10 flex items-center justify-between px-4 select-none"
      style={{
        background: 'var(--surface-solid)',
        borderBottom: '1px solid var(--border-subtle)',
        zIndex: 50,
        position: 'relative',
      }}
    >
      <div className="flex items-center gap-2">
        <span
          className="text-xs font-semibold tracking-widest uppercase"
          style={{ color: 'var(--text-primary)', fontSize: '13px' }}
        >
          Cumster
        </span>
        <span
          className="px-1.5 py-0.5 rounded text-[10px] font-mono font-medium"
          style={{ background: 'var(--accent-dim)', color: 'var(--accent)' }}
        >
          v2.1.4
        </span>
      </div>

      <div className="flex items-center gap-4">
        <StatusBadge label="TOTAL" value={totalClients} color="var(--text-secondary)" />
        <div style={{ width: '1px', height: '16px', background: 'var(--border-subtle)' }} />
        <StatusBadge label="ONLINE" value={onlineClients} color="var(--status-online)" dot />
        <div style={{ width: '1px', height: '16px', background: 'var(--border-subtle)' }} />
        <StatusBadge label="OFFLINE" value={offlineClients} color="var(--status-offline)" />
        <div style={{ width: '1px', height: '16px', background: 'var(--border-subtle)' }} />
        <StatusBadge label="PENDING" value={0} color="var(--severity-medium)" />
      </div>
    </div>
  );
}

function StatusBadge({ label, value, color, dot }: { label: string; value: number; color: string; dot?: boolean }) {
  return (
    <div className="flex items-center gap-1.5">
      {dot && <span className="status-dot online pulse-dot" />}
      <span className="text-[10px] font-medium tracking-wide" style={{ color: 'var(--text-secondary)' }}>
        {label}
      </span>
      <span className="font-mono text-xs font-semibold" style={{ color }}>
        {value.toString().padStart(2, '0')}
      </span>
    </div>
  );
}
