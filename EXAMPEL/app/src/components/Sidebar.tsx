import { LayoutDashboard, Users, Wrench, Settings } from 'lucide-react';
import type { Tab } from '@/types';

interface SidebarProps {
  activeTab: string;
  onNavigate: (tab: Tab) => void;
}

const navItems = [
  { id: 'dashboard', label: 'Dashboard', icon: LayoutDashboard, type: 'dashboard' as const },
  { id: 'clients', label: 'Clients', icon: Users, type: 'clients' as const },
  { id: 'builder', label: 'Builder', icon: Wrench, type: 'builder' as const },
  { id: 'settings', label: 'Settings', icon: Settings, type: 'settings' as const },
];

export default function Sidebar({ activeTab, onNavigate }: SidebarProps) {
  const isActive = (id: string) => {
    return activeTab === id || activeTab.startsWith(id);
  };

  return (
    <div
      className="w-14 flex flex-col items-center py-3 gap-1 select-none"
      style={{
        background: 'var(--surface-solid)',
        borderRight: '1px solid var(--border-subtle)',
        zIndex: 40,
        position: 'relative',
      }}
    >
      {navItems.map(item => {
        const Icon = item.icon;
        const active = isActive(item.id);
        return (
          <button
            key={item.id}
            onClick={() =>
              onNavigate({
                id: item.id,
                title: item.label,
                type: item.type,
              })
            }
            className="relative w-10 h-10 flex items-center justify-center rounded transition-all duration-200 group"
            style={{
              background: active ? 'var(--accent-dim)' : 'transparent',
              color: active ? 'var(--accent)' : 'var(--text-secondary)',
            }}
            title={item.label}
          >
            {active && (
              <div
                className="absolute left-0 top-1/2 -translate-y-1/2 w-0.5 h-5 rounded-r"
                style={{ background: 'var(--accent)' }}
              />
            )}
            <Icon size={18} strokeWidth={active ? 2.5 : 1.5} />
            
            {/* Tooltip */}
            <div
              className="absolute left-full ml-2 px-2 py-1 rounded text-[11px] font-medium whitespace-nowrap opacity-0 group-hover:opacity-100 transition-opacity pointer-events-none"
              style={{
                background: 'var(--surface-solid)',
                border: '1px solid var(--border-subtle)',
                color: 'var(--text-primary)',
                zIndex: 100,
              }}
            >
              {item.label}
            </div>
          </button>
        );
      })}
    </div>
  );
}
