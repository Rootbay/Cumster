import { mockClients, mockActivities } from '@/data/mockData';
import {
  Users,
  Wifi,
  WifiOff,
  Clock,
  AlertTriangle,
  Shield,
  Zap,
  FileText,
} from 'lucide-react';

export default function Dashboard() {
  const totalClients = mockClients.length;
  const onlineClients = mockClients.filter(c => c.status === 'online').length;
  const offlineClients = mockClients.filter(c => c.status === 'offline').length;

  const stats = [
    { label: 'TOTAL CLIENTS', value: totalClients, icon: Users, color: 'var(--text-primary)', bg: 'rgba(255,255,255,0.05)' },
    { label: 'ONLINE', value: onlineClients, icon: Wifi, color: 'var(--status-online)', bg: 'rgba(0, 208, 132, 0.1)' },
    { label: 'OFFLINE', value: offlineClients, icon: WifiOff, color: 'var(--status-offline)', bg: 'rgba(107, 107, 120, 0.1)' },
    { label: 'PENDING TASKS', value: 0, icon: Clock, color: 'var(--severity-medium)', bg: 'rgba(255, 184, 0, 0.1)' },
  ];

  const quickActions = [
    { label: 'Remote Desktop', icon: Zap, desc: 'Connect to active client' },
    { label: 'Shell Access', icon: Shield, desc: 'Open terminal session' },
    { label: 'File Manager', icon: FileText, desc: 'Browse client files' },
    { label: 'Build Client', icon: AlertTriangle, desc: 'Create new build' },
  ];

  return (
    <div className="h-full overflow-y-auto p-5">
      {/* Stats Grid */}
      <div className="grid grid-cols-4 gap-3 mb-5">
        {stats.map(stat => {
          const Icon = stat.icon;
          return (
            <div
              key={stat.label}
              className="glass-panel rounded p-4"
            >
              <div className="flex items-center justify-between mb-2">
                <span className="text-[10px] font-semibold tracking-wider" style={{ color: 'var(--text-secondary)' }}>
                  {stat.label}
                </span>
                <div
                  className="w-7 h-7 rounded flex items-center justify-center"
                  style={{ background: stat.bg }}
                >
                  <Icon size={14} style={{ color: stat.color }} />
                </div>
              </div>
              <div className="font-mono text-2xl font-bold" style={{ color: stat.color }}>
                {stat.value.toString().padStart(2, '0')}
              </div>
            </div>
          );
        })}
      </div>

      <div className="grid grid-cols-3 gap-3">
        {/* Quick Actions */}
        <div className="col-span-1 glass-panel rounded p-4">
          <h3 className="text-[11px] font-semibold tracking-wider mb-3" style={{ color: 'var(--text-secondary)' }}>
            QUICK ACTIONS
          </h3>
          <div className="flex flex-col gap-1.5">
            {quickActions.map(action => {
              const Icon = action.icon;
              return (
                <button
                  key={action.label}
                  className="flex items-center gap-2.5 px-3 py-2.5 rounded text-left transition-colors duration-150"
                  style={{ color: 'var(--text-primary)' }}
                  onMouseEnter={(e) => {
                    e.currentTarget.style.background = 'var(--surface-hover)';
                  }}
                  onMouseLeave={(e) => {
                    e.currentTarget.style.background = 'transparent';
                  }}
                >
                  <Icon size={14} style={{ color: 'var(--accent)' }} />
                  <div>
                    <div className="text-xs font-medium">{action.label}</div>
                    <div className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                      {action.desc}
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        {/* Recent Activity */}
        <div className="col-span-2 glass-panel rounded p-4">
          <h3 className="text-[11px] font-semibold tracking-wider mb-3" style={{ color: 'var(--text-secondary)' }}>
            RECENT ACTIVITY
          </h3>
          <div className="flex flex-col">
            {mockActivities.slice(0, 8).map((activity, idx) => {
              const severityColors = {
                high: 'var(--severity-high)',
                medium: 'var(--severity-medium)',
                low: 'var(--status-online)',
              };
              return (
                <div
                  key={activity.id}
                  className="flex items-center gap-3 px-2 py-2 rounded"
                  style={{
                    borderBottom: idx < 7 ? '1px solid var(--border-subtle)' : 'none',
                  }}
                  onMouseEnter={(e) => {
                    e.currentTarget.style.background = 'var(--surface-hover)';
                  }}
                  onMouseLeave={(e) => {
                    e.currentTarget.style.background = 'transparent';
                  }}
                >
                  <div
                    className="w-1.5 h-1.5 rounded-full flex-shrink-0"
                    style={{ background: severityColors[activity.severity] }}
                  />
                  <span className="font-mono text-[10px] flex-shrink-0 w-16" style={{ color: 'var(--text-secondary)' }}>
                    {activity.timestamp.split(' ')[1]}
                  </span>
                  <span className="text-xs font-medium flex-shrink-0 w-28 truncate" style={{ color: 'var(--text-primary)' }}>
                    {activity.client}
                  </span>
                  <span
                    className="text-[10px] px-1.5 py-0.5 rounded flex-shrink-0"
                    style={{
                      background: severityColors[activity.severity] + '20',
                      color: severityColors[activity.severity],
                    }}
                  >
                    {activity.action}
                  </span>
                  <span className="text-[11px] truncate flex-1" style={{ color: 'var(--text-secondary)' }}>
                    {activity.details}
                  </span>
                </div>
              );
            })}
          </div>
        </div>
      </div>

      {/* System Overview */}
      <div className="mt-3 glass-panel rounded p-4">
        <h3 className="text-[11px] font-semibold tracking-wider mb-3" style={{ color: 'var(--text-secondary)' }}>
          SYSTEM OVERVIEW
        </h3>
        <div className="grid grid-cols-6 gap-4">
          {mockClients.slice(0, 6).map(client => (
            <div
              key={client.id}
              className="p-3 rounded"
              style={{ background: 'rgba(255,255,255,0.02)' }}
            >
              <div className="flex items-center gap-1.5 mb-1.5">
                <span className={`status-dot ${client.status}`} />
                <span className="text-xs font-medium truncate" style={{ color: 'var(--text-primary)' }}>
                  {client.hostname}
                </span>
              </div>
              <div className="font-mono text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                {client.os}
              </div>
              <div className="font-mono text-[10px] mt-0.5" style={{ color: 'var(--text-secondary)' }}>
                {client.ip}
              </div>
              <div className="flex items-center justify-between mt-1.5">
                <span className="text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                  {client.country}
                </span>
                <span className="font-mono text-[10px]" style={{ color: client.ping < 20 ? 'var(--status-online)' : 'var(--severity-medium)' }}>
                  {client.ping}ms
                </span>
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
