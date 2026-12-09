import { getCurrentWindow } from '@tauri-apps/api/window';
import { Minus, Square, X, Maximize2 } from 'lucide-react';
import { useState } from 'react';

export function TitleBar() {
  const [isMaximized, setIsMaximized] = useState(false);
  const win = getCurrentWindow();

  const handleMinimize = () => win.minimize();
  
  const handleMaximize = async () => {
    const max = await win.isMaximized();
    if (max) {
      await win.unmaximize();
      setIsMaximized(false);
    } else {
      await win.maximize();
      setIsMaximized(true);
    }
  };
  
  const handleClose = () => win.close();

  return (
    <div
      style={{
        height: 'var(--titlebar-height)',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        padding: '0 12px 0 16px',
        background: 'rgba(0,0,0,0.3)',
        borderBottom: '1px solid rgba(255,255,255,0.05)',
        flexShrink: 0,
        position: 'relative',
        zIndex: 50,
      }}
      data-tauri-drag-region
    >
      {/* Left: App Identity */}
      <div className="flex items-center gap-sm" style={{ pointerEvents: 'none' }}>
        <img 
          src="/nexora-logo.png" 
          alt="NEXORA"
          style={{ width: 20, height: 20, objectFit: 'contain' }}
        />
        <span style={{ 
          fontSize: 12, 
          fontWeight: 700, 
          letterSpacing: '0.12em',
          color: 'rgba(255,255,255,0.7)',
          textTransform: 'uppercase',
        }}>
          NEXORA
        </span>
      </div>

      {/* Center: Title */}
      <div
        style={{
          position: 'absolute',
          left: '50%',
          transform: 'translateX(-50%)',
          fontSize: 12,
          color: 'rgba(255,255,255,0.3)',
          letterSpacing: '0.08em',
          pointerEvents: 'none',
        }}
      >
        Minecraft Launcher
      </div>

      {/* Right: Window Controls */}
      <div className="flex items-center gap-xs" style={{ pointerEvents: 'auto' }}>
        <button
          onClick={handleMinimize}
          className="btn-window-control"
          title="Minimize"
          style={windowControlStyle}
        >
          <Minus size={12} />
        </button>
        <button
          onClick={handleMaximize}
          className="btn-window-control"
          title={isMaximized ? 'Restore' : 'Maximize'}
          style={windowControlStyle}
        >
          {isMaximized ? <Square size={10} /> : <Maximize2 size={11} />}
        </button>
        <button
          onClick={handleClose}
          title="Close"
          className="btn-window-control"
          style={windowControlStyle}
        >
          <X size={12} />
        </button>
      </div>
    </div>
  );
}

const windowControlStyle: React.CSSProperties = {
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'center',
  width: 28,
  height: 28,
  borderRadius: 8,
  border: 'none',
  background: 'transparent',
  color: 'rgba(255,255,255,0.4)',
  cursor: 'pointer',
  transition: 'all 150ms ease',
};

// Add hover styles via CSS
const style = document.createElement('style');
style.textContent = `
  .btn-window-control:hover {
    background: rgba(255,255,255,0.08) !important;
    color: rgba(255,255,255,0.9) !important;
  }
  .btn-window-control:last-child:hover {
    background: rgba(248,113,113,0.15) !important;
    color: #f87171 !important;
  }
`;
document.head.appendChild(style);
