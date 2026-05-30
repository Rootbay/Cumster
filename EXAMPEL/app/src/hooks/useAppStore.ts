import { useState, useCallback } from 'react';
import type { Tab, Client } from '@/types';

export function useAppStore() {
  const [activeTab, setActiveTab] = useState<string>('dashboard');
  const [tabs, setTabs] = useState<Tab[]>([
    { id: 'dashboard', title: 'Dashboard', type: 'dashboard' },
  ]);
  const [selectedClientId, setSelectedClientId] = useState<string | null>(null);
  const [contextMenu, setContextMenu] = useState<{
    visible: boolean;
    x: number;
    y: number;
    clientId: string | null;
  }>({ visible: false, x: 0, y: 0, clientId: null });

  const openTab = useCallback((tab: Tab) => {
    setTabs(prev => {
      const exists = prev.find(t => t.id === tab.id);
      if (exists) return prev;
      return [...prev, tab];
    });
    setActiveTab(tab.id);
  }, []);

  const closeTab = useCallback((tabId: string) => {
    setTabs(prev => {
      const filtered = prev.filter(t => t.id !== tabId);
      if (filtered.length === 0) {
        filtered.push({ id: 'dashboard', title: 'Dashboard', type: 'dashboard' });
      }
      return filtered;
    });
    setActiveTab(prev => {
      if (prev === tabId) {
        return tabs.find(t => t.id !== tabId)?.id || 'dashboard';
      }
      return prev;
    });
  }, [tabs]);

  const showContextMenu = useCallback((x: number, y: number, clientId: string) => {
    setContextMenu({ visible: true, x, y, clientId });
  }, []);

  const hideContextMenu = useCallback(() => {
    setContextMenu(prev => ({ ...prev, visible: false, clientId: null }));
  }, []);

  const openClientTool = useCallback((client: Client, toolType: Tab['type']) => {
    const tabId = `${toolType}-${client.id}`;
    const titles: Record<string, string> = {
      'remote-desktop': `RDP: ${client.hostname}`,
      'shell': `Shell: ${client.hostname}`,
      'file-explorer': `Files: ${client.hostname}`,
      'webcam': `Cam: ${client.hostname}`,
      'audio': `Audio: ${client.hostname}`,
      'keylogger': `Keys: ${client.hostname}`,
      'registry': `Reg: ${client.hostname}`,
      'avnc': `AVNC: ${client.hostname}`,
      'client-controls': `Controls: ${client.hostname}`,
      'notes': `Notes: ${client.hostname}`,
    };
    openTab({
      id: tabId,
      title: titles[toolType] || toolType,
      type: toolType,
      clientId: client.id,
    });
    hideContextMenu();
  }, [openTab, hideContextMenu]);

  return {
    activeTab,
    setActiveTab,
    tabs,
    openTab,
    closeTab,
    selectedClientId,
    setSelectedClientId,
    contextMenu,
    showContextMenu,
    hideContextMenu,
    openClientTool,
  };
}
