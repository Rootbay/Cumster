import { useState } from 'react';
import { FolderOpen, ChevronRight, ChevronDown, File, Download, Upload, Trash2, Edit, Folder } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

interface FileNode {
  name: string;
  type: 'folder' | 'file';
  size?: string;
  modified?: string;
  children?: FileNode[];
  expanded?: boolean;
}

function createMockFileSystem(client: Client): FileNode[] {
  return [
    {
      name: 'C:',
      type: 'folder',
      expanded: true,
      children: [
        {
          name: 'Users',
          type: 'folder',
          expanded: true,
          children: [
            {
              name: client.username,
              type: 'folder',
              expanded: true,
              children: [
                { name: 'Desktop', type: 'folder', children: [
                  { name: 'report_q4.pdf', type: 'file', size: '2.4 MB', modified: '2024-01-10' },
                  { name: 'budget_2024.xlsx', type: 'file', size: '156 KB', modified: '2024-01-08' },
                ]},
                { name: 'Documents', type: 'folder', children: [
                  { name: 'contract.docx', type: 'file', size: '45 KB', modified: '2024-01-12' },
                  { name: 'notes.txt', type: 'file', size: '2 KB', modified: '2024-01-15' },
                ]},
                { name: 'Downloads', type: 'folder', children: [
                  { name: 'installer.exe', type: 'file', size: '18.2 MB', modified: '2024-01-05' },
                  { name: 'update.zip', type: 'file', size: '4.7 MB', modified: '2024-01-14' },
                ]},
                { name: 'AppData', type: 'folder', children: [] },
              ],
            },
          ],
        },
        { name: 'Program Files', type: 'folder', children: [] },
        { name: 'Windows', type: 'folder', children: [] },
      ],
    },
  ];
}

export default function FileExplorer({ client }: Props) {
  const [fileSystem, setFileSystem] = useState<FileNode[]>(() => createMockFileSystem(client));
  const [selectedFile, setSelectedFile] = useState<string | null>(null);
  const currentPath = `C:\\Users\\${client.username}`;

  const toggleFolder = (path: string, nodes: FileNode[]): FileNode[] => {
    return nodes.map(node => {
      if (node.name === path.split('/').pop()) {
        return { ...node, expanded: !node.expanded };
      }
      if (node.children) {
        return { ...node, children: toggleFolder(path, node.children) };
      }
      return node;
    });
  };

  const renderTree = (nodes: FileNode[], depth = 0) => {
    return nodes.map(node => (
      <div key={node.name + depth}>
        <div
          className="flex items-center gap-1 px-2 py-0.5 cursor-pointer transition-colors"
          style={{
            paddingLeft: `${depth * 16 + 8}px`,
            background: selectedFile === node.name ? 'var(--accent-dim)' : 'transparent',
          }}
          onClick={() => {
            if (node.type === 'folder') {
              setFileSystem(prev => toggleFolder(node.name, prev));
            }
            setSelectedFile(node.name);
          }}
          onMouseEnter={(e) => {
            if (selectedFile !== node.name) {
              e.currentTarget.style.background = 'var(--surface-hover)';
            }
          }}
          onMouseLeave={(e) => {
            if (selectedFile !== node.name) {
              e.currentTarget.style.background = 'transparent';
            }
          }}
        >
          {node.type === 'folder' && (
            <span className="flex-shrink-0" style={{ color: 'var(--text-secondary)' }}>
              {node.expanded ? <ChevronDown size={12} /> : <ChevronRight size={12} />}
            </span>
          )}
          {node.type === 'folder' ? (
            <Folder size={13} style={{ color: 'var(--accent)' }} />
          ) : (
            <File size={13} style={{ color: 'var(--text-secondary)' }} />
          )}
          <span className="text-[11px] truncate" style={{ color: 'var(--text-primary)' }}>
            {node.name}
          </span>
        </div>
        {node.type === 'folder' && node.expanded && node.children && (
          <div>{renderTree(node.children, depth + 1)}</div>
        )}
      </div>
    ));
  };

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2">
          <FolderOpen size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            {client.hostname}
          </span>
          <span className="font-mono text-[10px]" style={{ color: 'var(--text-secondary)' }}>
            {currentPath}
          </span>
        </div>

        <div className="flex items-center gap-1">
          {[
            { icon: Upload, label: 'Upload' },
            { icon: Download, label: 'Download' },
            { icon: Edit, label: 'Rename' },
            { icon: Trash2, label: 'Delete' },
          ].map(({ icon: Icon, label }) => (
            <button
              key={label}
              className="flex items-center justify-center w-7 h-7 rounded transition-colors"
              style={{ color: 'var(--text-secondary)' }}
              title={label}
              onMouseEnter={(e) => {
                e.currentTarget.style.background = 'var(--surface-hover)';
                e.currentTarget.style.color = 'var(--accent)';
              }}
              onMouseLeave={(e) => {
                e.currentTarget.style.background = 'transparent';
                e.currentTarget.style.color = 'var(--text-secondary)';
              }}
            >
              <Icon size={13} />
            </button>
          ))}
        </div>
      </div>

      {/* File tree */}
      <div className="flex-1 overflow-auto py-1">
        {renderTree(fileSystem)}
      </div>
    </div>
  );
}
