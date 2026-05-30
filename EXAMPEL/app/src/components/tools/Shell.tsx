import { useState, useRef, useEffect } from 'react';
import { Terminal, Send } from 'lucide-react';
import type { Client } from '@/types';

interface Props {
  client: Client;
}

export default function Shell({ client }: Props) {
  const [shellType, setShellType] = useState<'cmd' | 'powershell' | 'bash'>('powershell');
  const [command, setCommand] = useState('');
  const [history, setHistory] = useState<{ text: string; type: 'input' | 'output' | 'error' }[]>([
    { text: `Windows PowerShell`, type: 'output' },
    { text: `Copyright (C) Microsoft Corporation. All rights reserved.`, type: 'output' },
    { text: ``, type: 'output' },
    { text: `PS C:\Users\${client.username}> whoami`, type: 'input' },
    { text: `desktop-${client.username.toLowerCase().replace('.', '')}\\${client.username}`, type: 'output' },
    { text: ``, type: 'output' },
    { text: `PS C:\Users\${client.username}> systeminfo | findstr "OS"`, type: 'input' },
    { text: `OS Name:                   ${client.os}`, type: 'output' },
    { text: `OS Version:                10.0.22631 N/A Build 22631`, type: 'output' },
    { text: `OS Manufacturer:           Microsoft Corporation`, type: 'output' },
    { text: ``, type: 'output' },
    { text: `PS C:\Users\${client.username}> ipconfig`, type: 'input' },
    { text: `Windows IP Configuration`, type: 'output' },
    { text: ``, type: 'output' },
    { text: `Ethernet adapter Ethernet:`, type: 'output' },
    { text: `   IPv4 Address. . . . . . . . . . . : ${client.ip}`, type: 'output' },
    { text: `   Subnet Mask . . . . . . . . . . . : 255.255.255.0`, type: 'output' },
    { text: `   Default Gateway . . . . . . . . . : 192.168.1.1`, type: 'output' },
    { text: ``, type: 'output' },
    { text: `PS C:\Users\${client.username}> _`, type: 'input' },
  ]);
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [history]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!command.trim()) return;

    const newHistory = [...history];
    // Remove cursor from last line
    if (newHistory.length > 0 && newHistory[newHistory.length - 1].text.endsWith('_')) {
      newHistory[newHistory.length - 1].text = newHistory[newHistory.length - 1].text.slice(0, -1);
    }

    newHistory.push({ text: `PS C:\\Users\\${client.username}> ${command}`, type: 'input' });
    
    // Simulated responses
    const responses: Record<string, string> = {
      'dir': 'Volume in drive C is Windows\nDirectory of C:\\Users\\${username}\n\n01/15/2024  09:30 AM    <DIR>          .\n01/15/2024  09:30 AM    <DIR>          ..\n01/10/2024  02:15 PM    <DIR>          Documents\n01/12/2024  11:45 AM    <DIR>          Downloads\n01/08/2024  04:20 PM    <DIR>          Desktop\n               0 File(s)              0 bytes\n               5 Dir(s)  142,384,521,216 bytes free',
      'tasklist': 'Image Name                     PID Session Name        Session#    Mem Usage\n========================= ======== ================ =========== ============\nsvchost.exe                    384 Services                   0     12,544 K\nexplorer.exe                  1520 Console                    1    145,832 K\ncmd.exe                       2848 Console                    1      4,216 K\npowershell.exe                3156 Console                    1     78,432 K',
      'netstat': 'Active Connections\n\n  Proto  Local Address          Foreign Address        State\n  TCP    127.0.0.1:49698        127.0.0.1:49699        ESTABLISHED\n  TCP    192.168.1.45:49234     20.190.159.68:443      ESTABLISHED\n  TCP    192.168.1.45:49256     142.250.185.78:443     ESTABLISHED',
    };

    const response = responses[command.toLowerCase()];
    if (response) {
      response.split('\n').forEach(line => {
        newHistory.push({ text: line, type: 'output' });
      });
    } else if (command.toLowerCase() === 'cls' || command.toLowerCase() === 'clear') {
      setHistory([{ text: `PS C:\\Users\\${client.username}> _`, type: 'input' }]);
      setCommand('');
      return;
    } else {
      newHistory.push({ text: `'${command}' is not recognized as an internal or external command,`, type: 'error' });
      newHistory.push({ text: `operable program or batch file.`, type: 'error' });
    }

    newHistory.push({ text: `PS C:\\Users\\${client.username}> _`, type: 'input' });
    setHistory(newHistory);
    setCommand('');
  };

  const shellLabels = {
    cmd: 'Command Prompt',
    powershell: 'PowerShell',
    bash: 'Bash',
  };

  return (
    <div className="h-full flex flex-col">
      {/* Toolbar */}
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{ borderBottom: '1px solid var(--border-subtle)', background: 'var(--surface-glass)' }}
      >
        <div className="flex items-center gap-2">
          <Terminal size={13} style={{ color: 'var(--accent)' }} />
          <span className="text-xs font-medium" style={{ color: 'var(--text-primary)' }}>
            {client.hostname}
          </span>
        </div>

        <div className="flex items-center gap-1">
          {(['powershell', 'cmd', 'bash'] as const).map(type => (
            <button
              key={type}
              onClick={() => setShellType(type)}
              className="px-2 py-0.5 rounded text-[10px] font-medium transition-colors"
              style={{
                background: shellType === type ? 'var(--accent-dim)' : 'transparent',
                color: shellType === type ? 'var(--accent)' : 'var(--text-secondary)',
              }}
            >
              {shellLabels[type]}
            </button>
          ))}
        </div>
      </div>

      {/* Terminal output */}
      <div
        ref={scrollRef}
        className="flex-1 overflow-y-auto p-3 font-mono text-xs"
        style={{ background: '#0c0c0c' }}
      >
        {history.map((line, idx) => (
          <div
            key={idx}
            className="whitespace-pre-wrap leading-5"
            style={{
              color: line.type === 'error' ? 'var(--severity-high)' : line.type === 'input' ? '#cccccc' : '#dddddd',
            }}
          >
            {line.type === 'input' && !line.text.startsWith('PS') ? (
              <span style={{ color: 'var(--accent)' }}>$ </span>
            ) : null}
            {line.text}
            {line.text.endsWith('_') && (
              <span className="terminal-cursor" style={{ color: 'var(--accent)' }}>|</span>
            )}
          </div>
        ))}
      </div>

      {/* Command input */}
      <form
        onSubmit={handleSubmit}
        className="flex items-center gap-2 px-3 py-2"
        style={{ borderTop: '1px solid var(--border-subtle)', background: 'var(--surface-solid)' }}
      >
        <span className="font-mono text-xs flex-shrink-0" style={{ color: 'var(--accent)' }}>
          PS&gt;
        </span>
        <input
          type="text"
          value={command}
          onChange={(e) => setCommand(e.target.value)}
          className="flex-1 bg-transparent font-mono text-xs outline-none"
          style={{ color: '#cccccc' }}
          placeholder="Enter command..."
          autoFocus
        />
        <button
          type="submit"
          className="flex items-center justify-center w-6 h-6 rounded transition-colors"
          style={{ color: 'var(--text-secondary)' }}
        >
          <Send size={12} />
        </button>
      </form>
    </div>
  );
}
