import { useEffect, useState } from 'react';
import { HashRouter as Router, Routes, Route, Navigate } from 'react-router-dom';
import { Toaster } from 'react-hot-toast';

import { Layout } from './components/layout/Layout';
import { TitleBar } from './components/layout/TitleBar';
import { LoadingScreen } from './components/ui/LoadingScreen';
import { ErrorBoundary } from './components/ui/ErrorBoundary';
import { HomePage } from './pages/Home/HomePage';
import { AccountsPage } from './pages/Accounts/AccountsPage';
import { SkinStudioPage } from './pages/SkinStudio/SkinStudioPage';
import { CapeStudioPage } from './pages/CapeStudio/CapeStudioPage';
import { ModManagerPage } from './pages/ModManager/ModManagerPage';
import { ShaderManagerPage } from './pages/ShaderManager/ShaderManagerPage';
import { ResourcePacksPage } from './pages/ResourcePacks/ResourcePacksPage';
import { ModpackManagerPage } from './pages/ModpackManager/ModpackManagerPage';
import { VersionManagerPage } from './pages/VersionManager/VersionManagerPage';
import { OptimizationPage } from './pages/Optimization/OptimizationPage';
import { SettingsPage } from './pages/Settings/SettingsPage';

import { useStore } from './services/store';
import './styles/globals.css';

function App() {
  const [isLoading, setIsLoading] = useState(true);
  const [showSplash, setShowSplash] = useState(true);
  const { init } = useStore();

  useEffect(() => {
    const initApp = async () => {
      try {
        await init();
      } catch (err) {
        console.error('Init error:', err);
      } finally {
        // Minimum loading time for animation
        setTimeout(() => {
          setIsLoading(false);
          setTimeout(() => setShowSplash(false), 600);
        }, 1800);
      }
    };
    initApp();
  }, []);

  return (
    <Router>
      <div className="flex flex-col h-full" style={{ background: 'var(--color-bg)' }}>
        <TitleBar />
        
        <ErrorBoundary>
          <Layout>
            <Routes>
              <Route path="/" element={<Navigate to="/home" replace />} />
              <Route path="/home" element={<HomePage />} />
              <Route path="/accounts" element={<AccountsPage />} />
              <Route path="/skin-studio" element={<SkinStudioPage />} />
              <Route path="/cape-studio" element={<CapeStudioPage />} />
              <Route path="/mods" element={<ModManagerPage />} />
              <Route path="/shaders" element={<ShaderManagerPage />} />
              <Route path="/resource-packs" element={<ResourcePacksPage />} />
              <Route path="/modpacks" element={<ModpackManagerPage />} />
              <Route path="/versions" element={<VersionManagerPage />} />
              <Route path="/optimization" element={<OptimizationPage />} />
              <Route path="/settings" element={<SettingsPage />} />
            </Routes>
          </Layout>
        </ErrorBoundary>
        {showSplash && <LoadingScreen done={!isLoading} />}

        <Toaster
          position="bottom-right"
          toastOptions={{
            style: {
              background: 'rgba(10, 10, 10, 0.95)',
              border: '1px solid rgba(255,255,255,0.10)',
              color: 'rgba(255,255,255,0.90)',
              borderRadius: '12px',
              backdropFilter: 'blur(20px)',
              fontSize: '13px',
              padding: '12px 16px',
            },
            success: {
              iconTheme: { primary: '#4ade80', secondary: 'transparent' },
            },
            error: {
              iconTheme: { primary: '#f87171', secondary: 'transparent' },
            },
            duration: 3000,
          }}
        />
      </div>
    </Router>
  );
}

export default App;
