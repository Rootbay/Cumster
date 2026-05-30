import { useCallback } from 'react';
import ParticleBackground from '@/components/ParticleBackground';
import TopBar from '@/components/TopBar';
import Sidebar from '@/components/Sidebar';
import TabBar from '@/components/TabBar';
import ContextMenu from '@/components/ContextMenu';
import Dashboard from '@/pages/Dashboard';
import Clients from '@/pages/Clients';
import Builder from '@/pages/Builder';
import SettingsPage from '@/pages/Settings';
import RemoteDesktop from '@/components/tools/RemoteDesktop';
import Shell from '@/components/tools/Shell';
import FileExplorer from '@/components/tools/FileExplorer';
import WebcamView from '@/components/tools/WebcamView';
import AudioStream from '@/components/tools/AudioStream';
import Keylogger from '@/components/tools/Keylogger';
import RegistryEditor from '@/components/tools/RegistryEditor';
import AVNCView from '@/components/tools/AVNCView';
import ClientControls from '@/components/tools/ClientControls';
import Notes from '@/components/tools/Notes';
import { useAppStore } from '@/hooks/useAppStore';
import { mockClients } from '@/data/mockData';
import type { Client, Tab } from '@/types';

export default function App() {
  const {
    activeTab,
    setActiveTab,
    tabs,
    openTab,
    closeTab,
    contextMenu,
    showContextMenu,
    hideContextMenu,
    openClientTool,
  } = useAppStore();

  const handleNavigate = useCallback(
    (tab: Tab) => {
      openTab(tab);
    },
    [openTab]
  );

  const handleContextMenu = useCallback(
    (e: React.MouseEvent, client: Client) => {
      showContextMenu(e.clientX, e.clientY, client.id);
    },
    [showContextMenu]
  );

  const handleOpenClient = useCallback(
    (client: Client) => {
      openTab({
        id: `client-${client.id}`,
        title: client.hostname,
        type: 'clients',
        clientId: client.id,
      });
    },
    [openTab]
  );

  const handleContextMenuAction = useCallback(
    (client: Client, action: Tab['type']) => {
      openClientTool(client, action);
    },
    [openClientTool]
  );

  const renderActiveView = () => {
    const activeTabData = tabs.find(t => t.id === activeTab);
    if (!activeTabData) return null;

    switch (activeTabData.type) {
      case 'dashboard':
        return <Dashboard />;
      case 'clients':
        return (
          <Clients
            onContextMenu={handleContextMenu}
            onOpenClient={handleOpenClient}
          />
        );
      case 'builder':
        return <Builder />;
      case 'settings':
        return <SettingsPage />;
      case 'remote-desktop': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <RemoteDesktop client={client} /> : <Dashboard />;
      }
      case 'shell': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <Shell client={client} /> : <Dashboard />;
      }
      case 'file-explorer': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <FileExplorer client={client} /> : <Dashboard />;
      }
      case 'webcam': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <WebcamView client={client} /> : <Dashboard />;
      }
      case 'audio': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <AudioStream client={client} /> : <Dashboard />;
      }
      case 'keylogger': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <Keylogger client={client} /> : <Dashboard />;
      }
      case 'registry': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <RegistryEditor client={client} /> : <Dashboard />;
      }
      case 'avnc': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <AVNCView client={client} /> : <Dashboard />;
      }
      case 'client-controls': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <ClientControls client={client} /> : <Dashboard />;
      }
      case 'notes': {
        const client = mockClients.find(c => c.id === activeTabData.clientId);
        return client ? <Notes client={client} /> : <Dashboard />;
      }
      default:
        return <Dashboard />;
    }
  };

  const contextMenuClient = mockClients.find(c => c.id === contextMenu.clientId);

  return (
    <div className="h-screen w-screen flex flex-col overflow-hidden" style={{ background: '#000' }}>
      <ParticleBackground />

      <div className="relative flex flex-col h-full" style={{ zIndex: 10 }}>
        <TopBar />

        <div className="flex flex-1 overflow-hidden">
          <Sidebar activeTab={activeTab} onNavigate={handleNavigate} />

          <div className="flex-1 flex flex-col overflow-hidden">
            <TabBar
              tabs={tabs}
              activeTab={activeTab}
              onTabClick={setActiveTab}
              onTabClose={closeTab}
            />

            <div className="flex-1 overflow-hidden glass-panel">
              {renderActiveView()}
            </div>
          </div>
        </div>
      </div>

      {contextMenu.visible && contextMenuClient && (
        <ContextMenu
          x={contextMenu.x}
          y={contextMenu.y}
          client={contextMenuClient}
          onAction={(client, action) => {
            const toolType = action as Tab['type'];
            handleContextMenuAction(client, toolType);
          }}
          onClose={hideContextMenu}
        />
      )}
    </div>
  );
}
