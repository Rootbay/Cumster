import { useState } from 'react';
import { Settings2, ChevronRight, ChevronDown, Plus, Trash2, Edit } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

interface RegNode {
  name: string;
  type: 'key' | 'value';
  valueType?: string;
  data?: string;
  children?: RegNode[];
  expanded?: boolean;
}

const mockRegistry: RegNode[] = [
  {
    name: 'HKEY_CURRENT_USER',
    type: 'key',
    expanded: true,
    children: [
      {
        name: 'Software',
        type: 'key',
        expanded: true,
        children: [
          {
            name: 'Microsoft',
            type: 'key',
            children: [
              { name: 'Windows', type: 'key', children: [] },
              { name: 'Office', type: 'key', children: [] },
            ],
          },
          {
            name: 'Policies',
            type: 'key',
            expanded: true,
            children: [
              {
                name: 'EnableAutoUpdate',
                type: 'value',
                valueType: 'REG_DWORD',
                data: '0x00000001 (1)',
              },
              {
                name: 'DisableTaskMgr',
                type: 'value',
                valueType: 'REG_DWORD',
                data: '0x00000000 (0)',
              },
            ],
          },
          {
            name: 'Google',
            type: 'key',
            children: [
              { name: 'Chrome', type: 'key', children: [] },
            ],
          },
        ],
      },
      {
        name: 'Control Panel',
        type: 'key',
        children: [],
      },
      {
        name: 'Environment',
        type: 'key',
        children: [],
      },
    ],
  },
  {
    name: 'HKEY_LOCAL_MACHINE',
    type: 'key',
    children: [
      { name: 'SOFTWARE', type: 'key', children: [] },
      { name: 'SYSTEM', type: 'key', children: [] },
      { name: 'HARDWARE', type: 'key', children: [] },
    ],
  },
  {
    name: 'HKEY_USERS',
    type: 'key',
    children: [],
  },
  {
    name: 'HKEY_CLASSES_ROOT',
    type: 'key',
    children: [],
  },
];

export default function RegistryEditor({ client }: Props) {
  const [registry, setRegistry] = useState<RegNode[]>(mockRegistry);
  const [selectedKey, setSelectedKey] = useState<RegNode | null>(null);

  const toggleNode = (nodes: RegNode[], targetName: string): RegNode[] => {
    return nodes.map(node => {
      if (node.name === targetName && node.type === 'key') {
        return { ...node, expanded: !node.expanded };
      }
      if (node.children) {
        return { ...node, children: toggleNode(node.children, targetName) };
      }
      return node;
    });
  };

  const getValuesForKey = (key: RegNode): RegNode[] => {
    if (!key.children) return [];
    return key.children.filter(child => child.type === 'value');
  };

  const renderTree = (nodes: RegNode[], depth = 0) => {
    return nodes.map(node => (
      <div key={node.name + depth}>
        <div
          className="flex items-center gap-1 px-2 py-0.5 cursor-pointer transition-colors"
          style={{ paddingLeft: `${depth * 16 + 8}px` }}
          onClick={() => {
            if (node.type === 'key') {
              setRegistry(prev => toggleNode(prev, node.name));
              setSelectedKey(node);
            }
          }}
          onMouseEnter={(e) => {
            e.currentTarget.style.background = 'var(--surface-hover)';
          }}
          onMouseLeave={(e) => {
            e.currentTarget.style.background = 'transparent';
          }}
        >
          {node.type === 'key' && (
            <span style={{ color: 'var(--text-secondary)' }}>
              {node.expanded ? <ChevronDown size={12} /> : <ChevronRight size={12} />}
            </span>
          )}
          {node.type === 'key' && (
            <Settings2 size={12} style={{ color: 'var(--accent)' }} />
          )}
          <span
            className="text-[11px]"
            style={{
              color: node.type === 'key' ? 'var(--text-primary)' : 'var(--text-secondary)',
              fontWeight: node.type === 'key' ? 500 : 400,
            }}
          >
            {node.name}
          </span>
        </div>
        {node.type === 'key' && node.expanded && node.children && (
          <div>{renderTree(node.children, depth + 1)}</div>
        )}
      </div>
    ));
  };

  const values = selectedKey ? getValuesForKey(selectedKey) : [];

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2">
          <Settings2 size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            Registry Editor - {client.hostname}
          </span>
        </div>

        <div className="flex items-center gap-1">
          {[
            { icon: Plus, label: 'New' },
            { icon: Edit, label: 'Edit' },
            { icon: Trash2, label: 'Delete' },
          ].map(({ icon: Icon, label }) => (
            <button
              key={label}
              className="flex items-center justify-center w-6 h-6 rounded transition-colors"
              style={{ color: 'var(--text-secondary)' }}
              title={label}
            >
              <Icon size={12} />
            </button>
          ))}
        </div>
      </div>

      {/* Split view */}
      <div className="flex-1 flex overflow-hidden">
        {/* Tree */}
        <div className="w-1/2 overflow-auto border-r" style={{ borderColor: 'var(--border-subtle)' }}>
          {renderTree(registry)}
        </div>

        {/* Values */}
        <div className="w-1/2 overflow-auto">
          {selectedKey ? (
            <>
              <div
                className="px-3 py-2 text-[10px] font-semibold uppercase tracking-wider"
                style={{ color: 'var(--text-secondary)', borderBottom: '1px solid var(--border-subtle)' }}
              >
                Values for: {selectedKey.name}
              </div>
              {values.length > 0 ? (
                <table className="w-full">
                  <thead>
                    <tr style={{ borderBottom: '1px solid var(--border-subtle)' }}>
                      {['Name', 'Type', 'Data'].map(h => (
                        <th
                          key={h}
                          className="px-3 py-1.5 text-left text-[10px] font-semibold uppercase"
                          style={{ color: 'var(--text-secondary)' }}
                        >
                          {h}
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {values.map(val => (
                      <tr
                        key={val.name}
                        className="client-row"
                        style={{ borderBottom: '1px solid var(--border-subtle)' }}
                      >
                        <td className="px-3 py-1.5 text-[11px]" style={{ color: 'var(--text-primary)' }}>
                          {val.name}
                        </td>
                        <td className="px-3 py-1.5">
                          <span
                            className="text-[10px] px-1.5 py-0.5 rounded"
                            style={{ background: 'var(--accent-dim)', color: 'var(--accent)' }}
                          >
                            {val.valueType}
                          </span>
                        </td>
                        <td className="px-3 py-1.5 font-mono text-[11px]" style={{ color: 'var(--text-secondary)' }}>
                          {val.data}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              ) : (
                <div className="p-4 text-[11px] text-center" style={{ color: 'var(--text-secondary)' }}>
                  No values in this key
                </div>
              )}
            </>
          ) : (
            <div className="p-4 text-[11px] text-center" style={{ color: 'var(--text-secondary)' }}>
              Select a registry key to view its values
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
