import { useState, useMemo } from 'react';
import { Search, Filter, ExternalLink } from 'lucide-react';
import { mockClients } from '@/data/mockData';
import type { Client } from '@/types';

interface ClientsProps {
  onContextMenu: (e: React.MouseEvent, client: Client) => void;
  onOpenClient: (client: Client) => void;
}

export default function Clients({ onContextMenu, onOpenClient }: ClientsProps) {
  const [searchQuery, setSearchQuery] = useState('');
  const [statusFilter, setStatusFilter] = useState<'all' | 'online' | 'offline'>('all');
  const [selectedRows, setSelectedRows] = useState<Set<string>>(new Set());

  const filteredClients = useMemo(() => {
    return mockClients.filter(client => {
      const matchesSearch =
        !searchQuery ||
        client.hostname.toLowerCase().includes(searchQuery.toLowerCase()) ||
        client.username.toLowerCase().includes(searchQuery.toLowerCase()) ||
        client.hwid.toLowerCase().includes(searchQuery.toLowerCase()) ||
        client.ip.includes(searchQuery) ||
        client.os.toLowerCase().includes(searchQuery.toLowerCase());

      const matchesStatus = statusFilter === 'all' || client.status === statusFilter;

      return matchesSearch && matchesStatus;
    });
  }, [searchQuery, statusFilter]);

  const toggleRow = (id: string) => {
    setSelectedRows(prev => {
      const next = new Set(prev);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  const toggleAll = () => {
    if (selectedRows.size === filteredClients.length) {
      setSelectedRows(new Set());
    } else {
      setSelectedRows(new Set(filteredClients.map(c => c.id)));
    }
  };

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center gap-3 px-4 py-2.5"
        style={{
          borderBottom: '1px solid var(--border-subtle)',
          background: 'var(--surface-glass)',
        }}
      >
        <div className="flex items-center gap-2 flex-1">
          <Search size={13} style={{ color: 'var(--text-secondary)' }} />
          <input
            type="text"
            placeholder="Search clients..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="bg-transparent text-xs flex-1"
            style={{ color: 'var(--text-primary)' }}
          />
        </div>

        <div className="flex items-center gap-1">
          <Filter size={12} style={{ color: 'var(--text-secondary)' }} />
          {(['all', 'online', 'offline'] as const).map(filter => (
            <button
              key={filter}
              onClick={() => setStatusFilter(filter)}
              className="px-2.5 py-1 rounded text-[10px] font-medium uppercase tracking-wide transition-colors"
              style={{
                background: statusFilter === filter ? 'var(--accent-dim)' : 'transparent',
                color: statusFilter === filter ? 'var(--accent)' : 'var(--text-secondary)',
              }}
            >
              {filter}
            </button>
          ))}
        </div>

        <div className="font-mono text-[10px]" style={{ color: 'var(--text-secondary)' }}>
          {filteredClients.length} / {mockClients.length}
        </div>
      </div>

      {/* Table */}
      <div className="flex-1 overflow-auto">
        <table className="w-full">
          <thead>
            <tr style={{ borderBottom: '1px solid var(--border-subtle)' }}>
              <th className="w-8 px-3 py-2">
                <input
                  type="checkbox"
                  className="custom-checkbox"
                  checked={selectedRows.size === filteredClients.length && filteredClients.length > 0}
                  onChange={toggleAll}
                />
              </th>
              {['HWID', 'HOSTNAME', 'USERNAME', 'OS', 'IP', 'COUNTRY', 'PING', 'LAST SEEN', 'STATUS', ''].map(header => (
                <th
                  key={header}
                  className="px-3 py-2 text-left text-[10px] font-semibold tracking-wider uppercase"
                  style={{ color: 'var(--text-secondary)' }}
                >
                  {header}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {filteredClients.map(client => {
              const isSelected = selectedRows.has(client.id);
              return (
                <tr
                  key={client.id}
                  className={`client-row ${isSelected ? 'selected' : ''}`}
                  style={{ borderBottom: '1px solid var(--border-subtle)', height: '36px' }}
                  onContextMenu={(e) => {
                    e.preventDefault();
                    onContextMenu(e, client);
                  }}
                  onClick={() => toggleRow(client.id)}
                >
                  <td className="px-3 py-1">
                    <input
                      type="checkbox"
                      className="custom-checkbox"
                      checked={isSelected}
                      onChange={() => toggleRow(client.id)}
                      onClick={(e) => e.stopPropagation()}
                    />
                  </td>
                  <td className="px-3 py-1">
                    <span className="font-mono text-[11px]" style={{ color: 'var(--text-secondary)' }}>
                      {client.hwid}
                    </span>
                  </td>
                  <td className="px-3 py-1">
                    <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
                      {client.hostname}
                    </span>
                  </td>
                  <td className="px-3 py-1">
                    <span className="text-xs" style={{ color: 'var(--text-primary)' }}>
                      {client.username}
                    </span>
                  </td>
                  <td className="px-3 py-1">
                    <span className="font-mono text-[11px]" style={{ color: 'var(--text-secondary)' }}>
                      {client.os}
                    </span>
                  </td>
                  <td className="px-3 py-1">
                    <span className="font-mono text-[11px]" style={{ color: 'var(--text-primary)' }}>
                      {client.ip}
                    </span>
                  </td>
                  <td className="px-3 py-1">
                    <span
                      className="text-[10px] px-1.5 py-0.5 rounded font-medium"
                      style={{
                        background: 'rgba(255,255,255,0.05)',
                        color: 'var(--text-secondary)',
                      }}
                    >
                      {client.country}
                    </span>
                  </td>
                  <td className="px-3 py-1">
                    <span
                      className="font-mono text-[11px]"
                      style={{
                        color: client.ping < 20 ? 'var(--status-online)' : client.ping < 50 ? 'var(--severity-medium)' : 'var(--severity-high)',
                      }}
                    >
                      {client.ping}ms
                    </span>
                  </td>
                  <td className="px-3 py-1">
                    <span className="font-mono text-[11px]" style={{ color: 'var(--text-secondary)' }}>
                      {client.lastSeen}
                    </span>
                  </td>
                  <td className="px-3 py-1">
                    <div className="flex items-center gap-1.5">
                      <span className={`status-dot ${client.status}`} />
                      <span
                        className="text-[10px] font-medium capitalize"
                        style={{ color: client.status === 'online' ? 'var(--status-online)' : 'var(--status-offline)' }}
                      >
                        {client.status}
                      </span>
                    </div>
                  </td>
                  <td className="px-3 py-1">
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        onOpenClient(client);
                      }}
                      className="flex items-center gap-1 px-2 py-1 rounded text-[10px] transition-colors"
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
                      <ExternalLink size={11} />
                      Open
                    </button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
