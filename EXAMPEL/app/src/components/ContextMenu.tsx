import { useEffect, useRef } from 'react';
import {
  Monitor,
  Cast,
  Terminal,
  FolderOpen,
  Video,
  Volume2,
  Keyboard,
  Settings2,
  SlidersHorizontal,
  FileText,
  Unplug,
  Trash2,
} from 'lucide-react';
import { contextMenuItems } from '@/data/mockData';
import type { Client, ContextMenuType } from '@/types';

interface ContextMenuProps {
  x: number;
  y: number;
  client: Client;
  onAction: (client: Client, action: ContextMenuType) => void;
  onClose: () => void;
}

const iconMap: Record<string, React.ElementType> = {
  monitor: Monitor,
  cast: Cast,
  terminal: Terminal,
  'folder-open': FolderOpen,
  video: Video,
  'volume-2': Volume2,
  keyboard: Keyboard,
  'settings-2': Settings2,
  sliders: SlidersHorizontal,
  'file-text': FileText,
  unplug: Unplug,
  'trash-2': Trash2,
};

export default function ContextMenu({ x, y, client, onAction, onClose }: ContextMenuProps) {
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handleClick = () => onClose();
    const handleEsc = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    document.addEventListener('click', handleClick);
    document.addEventListener('keydown', handleEsc);
    return () => {
      document.removeEventListener('click', handleClick);
      document.removeEventListener('keydown', handleEsc);
    };
  }, [onClose]);

  // Adjust position to avoid viewport overflow
  const adjustedX = Math.min(x, window.innerWidth - 240);
  const adjustedY = Math.min(y, window.innerHeight - 400);

  return (
    <div
      ref={menuRef}
      className="context-menu-animate fixed py-1.5 rounded select-none"
      style={{
        left: adjustedX,
        top: adjustedY,
        width: '220px',
        background: 'var(--surface-glass)',
        backdropFilter: 'blur(24px)',
        WebkitBackdropFilter: 'blur(24px)',
        border: '1px solid var(--border-subtle)',
        boxShadow: '0 8px 32px rgba(0, 0, 0, 0.4)',
        zIndex: 200,
      }}
      onClick={(e) => e.stopPropagation()}
    >
      {/* Client header */}
      <div className="px-3 py-2 mb-1" style={{ borderBottom: '1px solid var(--border-subtle)' }}>
        <div className="text-xs font-semibold truncate" style={{ color: 'var(--text-primary)' }}>
          {client.hostname}
        </div>
        <div className="font-mono text-[10px] mt-0.5 truncate" style={{ color: 'var(--text-secondary)' }}>
          {client.hwid}
        </div>
      </div>

      {contextMenuItems.map((item, idx) => {
        if ('type' in item && item.type === 'separator') {
          return (
            <div
              key={`sep-${idx}`}
              className="my-1"
              style={{ height: '1px', background: 'var(--border-subtle)' }}
            />
          );
        }

        const menuItem = item as { id: ContextMenuType; label: string; icon: string; shortcut?: string; danger?: boolean };
        const Icon = iconMap[menuItem.icon];

        return (
          <button
            key={menuItem.id}
            onClick={() => {
              onAction(client, menuItem.id);
              onClose();
            }}
            className="w-full flex items-center gap-2.5 px-3 py-1.5 text-xs transition-colors duration-100"
            style={{
              color: menuItem.danger ? 'var(--severity-high)' : 'var(--text-primary)',
            }}
            onMouseEnter={(e) => {
              if (!menuItem.danger) {
                e.currentTarget.style.background = 'var(--accent-dim)';
                e.currentTarget.style.color = 'var(--accent)';
              } else {
                e.currentTarget.style.background = 'rgba(255, 51, 51, 0.15)';
              }
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.background = 'transparent';
              e.currentTarget.style.color = menuItem.danger ? 'var(--severity-high)' : 'var(--text-primary)';
            }}
          >
            {Icon && <Icon size={13} strokeWidth={1.5} />}
            <span className="flex-1 text-left">{menuItem.label}</span>
            {menuItem.shortcut && (
              <span className="font-mono text-[10px]" style={{ color: 'var(--text-secondary)' }}>
                {menuItem.shortcut}
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}
