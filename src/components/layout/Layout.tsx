import { ReactNode } from 'react';
import { motion } from 'framer-motion';
import { useLocation, useNavigate } from 'react-router-dom';
import {
  Home, User, Palette, Shield, Package,
  Layers, Image, Archive, GitBranch,
  Zap, Settings, ChevronRight
} from 'lucide-react';

const NAV_ITEMS = [
  { path: '/home', icon: Home, label: 'Home' },
  { path: '/accounts', icon: User, label: 'Accounts' },
  { path: '/skin-studio', icon: Palette, label: 'Skin Studio' },
  { path: '/cape-studio', icon: Shield, label: 'Cape Studio' },
  { path: '/mods', icon: Package, label: 'Mods' },
  { path: '/shaders', icon: Layers, label: 'Shaders' },
  { path: '/resource-packs', icon: Image, label: 'Resource Packs' },
  { path: '/modpacks', icon: Archive, label: 'Modpacks' },
  { path: '/versions', icon: GitBranch, label: 'Versions' },
  { path: '/optimization', icon: Zap, label: 'Optimize' },
  { path: '/settings', icon: Settings, label: 'Settings' },
];

interface LayoutProps {
  children: ReactNode;
}

export function Layout({ children }: LayoutProps) {
  const location = useLocation();
  const navigate = useNavigate();

  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      style={{
        display: 'flex',
        flex: 1,
        overflow: 'hidden',
        position: 'relative',
      }}
    >
      {/* Animated background */}
      <div
        style={{
          position: 'absolute',
          inset: 0,
          background: `
            radial-gradient(ellipse at 15% 25%, rgba(255,255,255,0.025) 0%, transparent 45%),
            radial-gradient(ellipse at 85% 75%, rgba(255,255,255,0.015) 0%, transparent 45%),
            radial-gradient(ellipse at 50% 50%, rgba(255,255,255,0.008) 0%, transparent 60%)
          `,
          pointerEvents: 'none',
        }}
      />

      {/* Sidebar */}
      <nav
        style={{
          width: 'var(--sidebar-width)',
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          padding: '12px 8px',
          gap: 4,
          background: 'rgba(0,0,0,0.3)',
          borderRight: '1px solid rgba(255,255,255,0.05)',
          flexShrink: 0,
          position: 'relative',
          zIndex: 10,
        }}
      >
        {NAV_ITEMS.map(({ path, icon: Icon, label }) => {
          const isActive = location.pathname === path;
          
          return (
            <NavButton
              key={path}
              isActive={isActive}
              label={label}
              onClick={() => navigate(path)}
            >
              <Icon size={18} strokeWidth={isActive ? 2 : 1.5} />
            </NavButton>
          );
        })}
      </nav>

      {/* Main Content */}
      <main
        style={{
          flex: 1,
          overflow: 'hidden',
          position: 'relative',
        }}
      >
        <AnimatedPage key={location.pathname}>
          {children}
        </AnimatedPage>
      </main>
    </motion.div>
  );
}

interface NavButtonProps {
  isActive: boolean;
  label: string;
  onClick: () => void;
  children: ReactNode;
}

function NavButton({ isActive, label, onClick, children }: NavButtonProps) {
  return (
    <button
      onClick={onClick}
      title={label}
      style={{
        width: 48,
        height: 48,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        borderRadius: 12,
        border: isActive ? '1px solid rgba(255,255,255,0.15)' : '1px solid transparent',
        background: isActive
          ? 'linear-gradient(135deg, rgba(255,255,255,0.12), rgba(255,255,255,0.06))'
          : 'transparent',
        color: isActive ? 'rgba(255,255,255,0.95)' : 'rgba(255,255,255,0.35)',
        cursor: 'pointer',
        transition: 'all 200ms cubic-bezier(0.4,0,0.2,1)',
        position: 'relative',
        boxShadow: isActive
          ? '0 4px 12px rgba(0,0,0,0.3), inset 0 1px 0 rgba(255,255,255,0.1)'
          : 'none',
      }}
      onMouseEnter={(e) => {
        if (!isActive) {
          (e.currentTarget as HTMLButtonElement).style.background = 'rgba(255,255,255,0.06)';
          (e.currentTarget as HTMLButtonElement).style.color = 'rgba(255,255,255,0.7)';
          (e.currentTarget as HTMLButtonElement).style.borderColor = 'rgba(255,255,255,0.08)';
        }
      }}
      onMouseLeave={(e) => {
        if (!isActive) {
          (e.currentTarget as HTMLButtonElement).style.background = 'transparent';
          (e.currentTarget as HTMLButtonElement).style.color = 'rgba(255,255,255,0.35)';
          (e.currentTarget as HTMLButtonElement).style.borderColor = 'transparent';
        }
      }}
    >
      {isActive && (
        <div
          style={{
            position: 'absolute',
            left: -9,
            width: 3,
            height: 20,
            borderRadius: 2,
            background: 'rgba(255,255,255,0.8)',
            boxShadow: '0 0 8px rgba(255,255,255,0.4)',
          }}
        />
      )}
      {children}
    </button>
  );
}

function AnimatedPage({ children }: { children: ReactNode }) {
  return (
    <motion.div
      initial={{ opacity: 0, x: 10 }}
      animate={{ opacity: 1, x: 0 }}
      exit={{ opacity: 0, x: -10 }}
      transition={{ duration: 0.2, ease: 'easeOut' }}
      style={{ width: '100%', height: '100%', overflow: 'hidden' }}
    >
      {children}
    </motion.div>
  );
}
