import { X } from 'lucide-react';
import type { Tab } from '@/types';

interface TabBarProps {
  tabs: Tab[];
  activeTab: string;
  onTabClick: (tabId: string) => void;
  onTabClose: (tabId: string) => void;
}

const tabIcons: Record<string, string> = {
  dashboard: '',
  clients: '',
  builder: '',
  settings: '',
  'remote-desktop': 'RDP',
  shell: 'SH',
  'file-explorer': 'FE',
  webcam: 'CAM',
  audio: 'AUD',
  keylogger: 'KEY',
  registry: 'REG',
  avnc: 'AVNC',
  'client-controls': 'CTRL',
  notes: 'NOTE',
};

export default function TabBar({ tabs, activeTab, onTabClick, onTabClose }: TabBarProps) {
  if (tabs.length === 0) return null;

  return (
    <div
      className="flex items-center h-9 overflow-x-auto select-none"
      style={{
        background: 'var(--surface-solid)',
        borderBottom: '1px solid var(--border-subtle)',
      }}
    >
      {tabs.map(tab => {
        const isActive = activeTab === tab.id;
        const prefix = tabIcons[tab.type];

        return (
          <button
            key={tab.id}
            onClick={() => onTabClick(tab.id)}
            className="group flex items-center gap-1.5 px-3 h-full min-w-[80px] max-w-[180px] relative transition-colors duration-150"
            style={{
              background: isActive ? 'var(--surface-glass)' : 'transparent',
              borderRight: '1px solid var(--border-subtle)',
              color: isActive ? 'var(--text-primary)' : 'var(--text-secondary)',
            }}
          >
            {isActive && (
              <div
                className="absolute top-0 left-0 right-0 h-[2px]"
                style={{ background: 'var(--accent)' }}
              />
            )}

            {prefix && (
              <span
                className="text-[9px] font-mono font-bold px-1 rounded"
                style={{
                  background: isActive ? 'var(--accent-dim)' : 'rgba(255,255,255,0.05)',
                  color: isActive ? 'var(--accent)' : 'var(--text-secondary)',
                }}
              >
                {prefix}
              </span>
            )}

            <span className="text-xs truncate flex-1 text-left">{tab.title}</span>

            {tabs.length > 1 && (
              <span
                onClick={(e) => {
                  e.stopPropagation();
                  onTabClose(tab.id);
                }}
                className="opacity-0 group-hover:opacity-100 flex items-center justify-center w-4 h-4 rounded hover:bg-white/10 transition-all"
              >
                <X size={10} />
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}
