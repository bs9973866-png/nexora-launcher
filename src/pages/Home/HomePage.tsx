import { useState, useEffect, useRef } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useNavigate } from 'react-router-dom';
import toast from 'react-hot-toast';
import {
  Play, ChevronDown, Package, Settings, Zap,
  User, Clock, Server, AlertCircle, Check, Loader
} from 'lucide-react';

import { useStore } from '../../services/store';

interface InstallProgress {
  stage: string;
  progress: number;
  current_file?: string;
  total_files?: number;
  downloaded_files?: number;
}

export function HomePage() {
  const { accounts, activeAccount, profiles, activeProfile, setActiveProfile, loadProfiles, isLaunching, setLaunching } = useStore();
  const navigate = useNavigate();
  
  const [showProfileSelect, setShowProfileSelect] = useState(false);
  const [isInstalling, setIsInstalling] = useState(false);
  const [installProgress, setInstallProgress] = useState<InstallProgress | null>(null);
  const [launchState, setLaunchState] = useState<'idle' | 'installing' | 'launching' | 'running'>('idle');
  const profileRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // Listen for install progress events
    const unlisten = listen<InstallProgress>('install_progress', (evt) => {
      setInstallProgress(evt.payload);
    });
    return () => { unlisten.then(fn => fn()); };
  }, []);

  useEffect(() => {
    const handleClickOutside = (e: MouseEvent) => {
      if (profileRef.current && !profileRef.current.contains(e.target as Node)) {
        setShowProfileSelect(false);
      }
    };
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, []);

  const handlePlay = async () => {
    if (!activeAccount) {
      toast.error('Please add an account first');
      navigate('/accounts');
      return;
    }
    if (!activeProfile) {
      toast.error('No profile selected');
      return;
    }

    setLaunching(true);
    setLaunchState('installing');
    setInstallProgress({ stage: 'Checking version...', progress: 0 });

    try {
      // Check if version is installed
      const installed: any[] = await invoke('get_installed_versions');
      const isInstalled = installed.some(v => v.id === activeProfile.version);

      if (!isInstalled) {
        setLaunchState('installing');
        toast(`Installing Minecraft ${activeProfile.version}...`, { icon: '📥' });
        
        await invoke('install_version', {
          versionId: activeProfile.version,
          loader: activeProfile.loader !== 'vanilla' ? activeProfile.loader : null,
          loaderVersion: activeProfile.loader_version || null,
        });
      }

      setLaunchState('launching');
      setInstallProgress({ stage: 'Launching...', progress: 100 });

      const result: any = await invoke('launch_minecraft', {
        profileId: activeProfile.id,
        accountId: activeAccount.id,
      });

      if (result.success) {
        setLaunchState('running');
        toast.success('Minecraft launched!');
        setTimeout(() => {
          setLaunchState('idle');
          setLaunching(false);
          setInstallProgress(null);
        }, 3000);
      } else {
        throw new Error(result.error || 'Launch failed');
      }
    } catch (err: any) {
      toast.error(err.toString());
      setLaunchState('idle');
      setLaunching(false);
      setInstallProgress(null);
    }
  };

  const getPlayButtonContent = () => {
    switch (launchState) {
      case 'installing':
        return (
          <div className="flex items-center gap-sm">
            <Loader size={20} className="animate-spin" />
            <span>INSTALLING</span>
          </div>
        );
      case 'launching':
        return (
          <div className="flex items-center gap-sm">
            <Loader size={20} className="animate-spin" />
            <span>LAUNCHING</span>
          </div>
        );
      case 'running':
        return (
          <div className="flex items-center gap-sm">
            <Check size={20} />
            <span>RUNNING</span>
          </div>
        );
      default:
        return (
          <div className="flex items-center gap-sm">
            <Play size={20} fill="currentColor" />
            <span>PLAY</span>
          </div>
        );
    }
  };

  return (
    <div
      style={{
        height: '100%',
        display: 'flex',
        flexDirection: 'column',
        padding: 'var(--content-padding)',
        gap: 24,
        overflow: 'hidden',
        position: 'relative',
      }}
    >
      {/* Background gradient orbs */}
      <div style={{
        position: 'absolute',
        top: -100,
        right: -100,
        width: 400,
        height: 400,
        borderRadius: '50%',
        background: 'radial-gradient(circle, rgba(255,255,255,0.025) 0%, transparent 70%)',
        filter: 'blur(60px)',
        pointerEvents: 'none',
      }} />
      <div style={{
        position: 'absolute',
        bottom: -50,
        left: 100,
        width: 300,
        height: 300,
        borderRadius: '50%',
        background: 'radial-gradient(circle, rgba(255,255,255,0.015) 0%, transparent 70%)',
        filter: 'blur(40px)',
        pointerEvents: 'none',
      }} />

      {/* Top Row: Account + Quick Stats */}
      <div className="flex items-center justify-between flex-shrink-0">
        {/* Account Info */}
        <motion.div
          initial={{ opacity: 0, y: -10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.4 }}
          className="glass-panel flex items-center gap-md"
          style={{ padding: '12px 16px', borderRadius: 'var(--radius-lg)', cursor: 'pointer' }}
          onClick={() => navigate('/accounts')}
        >
          <div style={{
            width: 36,
            height: 36,
            borderRadius: 10,
            background: activeAccount
              ? 'linear-gradient(135deg, rgba(255,255,255,0.15), rgba(255,255,255,0.05))'
              : 'rgba(255,255,255,0.05)',
            border: '1px solid rgba(255,255,255,0.12)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            overflow: 'hidden',
            flexShrink: 0,
          }}>
            {activeAccount?.skin_url ? (
              <img
                src={`https://mc-heads.net/avatar/${activeAccount.uuid}/36`}
                alt={activeAccount.username}
                style={{ width: '100%', height: '100%', imageRendering: 'pixelated' }}
                onError={(e) => {
                  (e.target as HTMLImageElement).style.display = 'none';
                }}
              />
            ) : (
              <User size={16} style={{ color: 'rgba(255,255,255,0.5)' }} />
            )}
          </div>
          <div>
            <div style={{ fontSize: 14, fontWeight: 600, color: 'var(--text-primary)' }}>
              {activeAccount?.username || 'No Account'}
            </div>
            <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>
              {activeAccount
                ? activeAccount.account_type === 'microsoft' ? 'Microsoft' 
                  : activeAccount.account_type === 'elyby' ? 'Ely.by'
                  : 'Offline Mode'
                : 'Click to add account'}
            </div>
          </div>
        </motion.div>

        {/* Quick Actions */}
        <motion.div
          initial={{ opacity: 0, y: -10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.4, delay: 0.1 }}
          className="flex items-center gap-sm"
        >
          <button
            className="glass-panel btn flex items-center gap-sm"
            style={{ padding: '10px 16px', borderRadius: 'var(--radius-lg)', fontSize: 13 }}
            onClick={() => navigate('/optimization')}
          >
            <Zap size={15} />
            Optimize
          </button>
          <button
            className="glass-panel btn-icon"
            style={{ padding: 10, borderRadius: 'var(--radius-lg)', cursor: 'pointer' }}
            onClick={() => navigate('/settings')}
          >
            <Settings size={16} style={{ color: 'rgba(255,255,255,0.5)' }} />
          </button>
        </motion.div>
      </div>

      {/* Main Play Area */}
      <div className="flex flex-1 gap-lg overflow-hidden">
        {/* Left: Play Panel */}
        <motion.div
          initial={{ opacity: 0, scale: 0.97 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ duration: 0.5, delay: 0.15 }}
          className="glass-panel flex flex-col items-center justify-center"
          style={{
            flex: 1,
            padding: 'var(--content-padding)',
            gap: 32,
            minHeight: 0,
          }}
        >
          {/* Logo */}
          <motion.img
            src="/nexora-logo.png"
            alt="NEXORA"
            animate={{ y: [0, -6, 0] }}
            transition={{ duration: 4, repeat: Infinity, ease: 'easeInOut' }}
            style={{
              width: 80,
              height: 80,
              objectFit: 'contain',
              filter: 'drop-shadow(0 0 20px rgba(255,255,255,0.12))',
            }}
          />

          {/* Profile selector */}
          <div ref={profileRef} style={{ position: 'relative', width: '100%', maxWidth: 360 }}>
            <button
              className="glass"
              onClick={() => setShowProfileSelect(!showProfileSelect)}
              style={{
                width: '100%',
                padding: '14px 16px',
                borderRadius: 'var(--radius-lg)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'space-between',
                cursor: 'pointer',
                border: '1px solid rgba(255,255,255,0.10)',
                background: 'rgba(255,255,255,0.05)',
                transition: 'all var(--transition-base)',
              }}
            >
              <div style={{ textAlign: 'left' }}>
                <div style={{ fontSize: 15, fontWeight: 600, color: 'var(--text-primary)' }}>
                  {activeProfile?.name || 'No Profile'}
                </div>
                <div style={{ fontSize: 12, color: 'var(--text-secondary)', marginTop: 2 }}>
                  Minecraft {activeProfile?.version || '—'} · {activeProfile?.loader || 'vanilla'}
                  {activeProfile?.mod_count ? ` · ${activeProfile.mod_count} mods` : ''}
                </div>
              </div>
              <ChevronDown
                size={16}
                style={{
                  color: 'rgba(255,255,255,0.4)',
                  transform: showProfileSelect ? 'rotate(180deg)' : 'none',
                  transition: 'transform 0.2s',
                  flexShrink: 0,
                }}
              />
            </button>

            {/* Profile Dropdown */}
            <AnimatePresence>
              {showProfileSelect && (
                <motion.div
                  initial={{ opacity: 0, y: -8, scale: 0.97 }}
                  animate={{ opacity: 1, y: 0, scale: 1 }}
                  exit={{ opacity: 0, y: -8, scale: 0.97 }}
                  transition={{ duration: 0.15 }}
                  style={{
                    position: 'absolute',
                    bottom: '100%',
                    left: 0,
                    right: 0,
                    marginBottom: 8,
                    background: 'rgba(8,8,8,0.97)',
                    border: '1px solid rgba(255,255,255,0.12)',
                    borderRadius: 'var(--radius-lg)',
                    overflow: 'hidden',
                    boxShadow: '0 16px 48px rgba(0,0,0,0.6)',
                    backdropFilter: 'blur(20px)',
                    zIndex: 100,
                    maxHeight: 240,
                    overflowY: 'auto',
                  }}
                >
                  {profiles.length === 0 ? (
                    <div style={{ padding: '16px', textAlign: 'center', color: 'var(--text-muted)', fontSize: 13 }}>
                      No profiles. Create one in Versions.
                    </div>
                  ) : (
                    profiles.map(profile => (
                      <button
                        key={profile.id}
                        onClick={async () => {
                          await setActiveProfile(profile.id);
                          setShowProfileSelect(false);
                        }}
                        style={{
                          width: '100%',
                          padding: '12px 16px',
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'space-between',
                          background: profile.is_active ? 'rgba(255,255,255,0.08)' : 'transparent',
                          border: 'none',
                          cursor: 'pointer',
                          color: 'var(--text-primary)',
                          transition: 'background 0.15s',
                          borderBottom: '1px solid rgba(255,255,255,0.05)',
                        }}
                        onMouseEnter={e => (e.currentTarget.style.background = 'rgba(255,255,255,0.06)')}
                        onMouseLeave={e => (e.currentTarget.style.background = profile.is_active ? 'rgba(255,255,255,0.08)' : 'transparent')}
                      >
                        <div style={{ textAlign: 'left' }}>
                          <div style={{ fontSize: 14, fontWeight: 500 }}>{profile.name}</div>
                          <div style={{ fontSize: 11, color: 'var(--text-secondary)', marginTop: 2 }}>
                            {profile.version} · {profile.loader}
                          </div>
                        </div>
                        {profile.is_active && <Check size={14} style={{ color: 'var(--color-success)' }} />}
                      </button>
                    ))
                  )}
                  <button
                    onClick={() => { navigate('/versions'); setShowProfileSelect(false); }}
                    style={{
                      width: '100%',
                      padding: '12px 16px',
                      background: 'transparent',
                      border: 'none',
                      cursor: 'pointer',
                      color: 'var(--text-secondary)',
                      fontSize: 13,
                      display: 'flex',
                      alignItems: 'center',
                      gap: 8,
                    }}
                  >
                    + Create new profile
                  </button>
                </motion.div>
              )}
            </AnimatePresence>
          </div>

          {/* Install Progress */}
          <AnimatePresence>
            {installProgress && (
              <motion.div
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0 }}
                style={{ width: '100%', maxWidth: 360 }}
              >
                <div style={{ fontSize: 12, color: 'var(--text-secondary)', marginBottom: 8, textAlign: 'center' }}>
                  {installProgress.stage}
                </div>
                <div className="progress-track">
                  <div
                    className="progress-bar"
                    style={{ width: `${installProgress.progress}%` }}
                  />
                </div>
                {installProgress.total_files && (
                  <div style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 6, textAlign: 'center' }}>
                    {installProgress.downloaded_files} / {installProgress.total_files} files
                  </div>
                )}
              </motion.div>
            )}
          </AnimatePresence>

          {/* Play Button */}
          <motion.button
            className="btn-play"
            onClick={handlePlay}
            disabled={launchState !== 'idle'}
            whileHover={launchState === 'idle' ? { scale: 1.03 } : {}}
            whileTap={launchState === 'idle' ? { scale: 0.97 } : {}}
            style={{
              opacity: launchState !== 'idle' ? 0.7 : 1,
              cursor: launchState !== 'idle' ? 'not-allowed' : 'pointer',
              minWidth: 200,
            }}
          >
            {getPlayButtonContent()}
          </motion.button>

          {/* Warning for offline */}
          {activeAccount?.account_type === 'offline' && (
            <div className="flex items-center gap-sm" style={{
              padding: '8px 12px',
              background: 'rgba(251,191,36,0.08)',
              border: '1px solid rgba(251,191,36,0.15)',
              borderRadius: 'var(--radius-sm)',
              color: 'var(--color-warning)',
              fontSize: 11,
            }}>
              <AlertCircle size={12} />
              Offline mode — online servers may require a licensed account
            </div>
          )}
        </motion.div>

        {/* Right: Info Panels */}
        <motion.div
          initial={{ opacity: 0, x: 20 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ duration: 0.5, delay: 0.2 }}
          style={{
            width: 260,
            display: 'flex',
            flexDirection: 'column',
            gap: 12,
            flexShrink: 0,
          }}
        >
          {/* Profile Details */}
          {activeProfile && (
            <div className="glass-panel" style={{ padding: 16, flex: 'none' }}>
              <div style={{ fontSize: 11, fontWeight: 600, letterSpacing: '0.08em', color: 'var(--text-muted)', textTransform: 'uppercase', marginBottom: 12 }}>
                Active Profile
              </div>
              <InfoRow label="Version" value={activeProfile.version} />
              <InfoRow label="Loader" value={activeProfile.loader} />
              <InfoRow label="Mods" value={String(activeProfile.mod_count || 0)} />
              <InfoRow label="RAM" value={`${activeProfile.min_ram}–${activeProfile.max_ram} MB`} />
              <div style={{ marginTop: 12, borderTop: '1px solid rgba(255,255,255,0.05)', paddingTop: 12 }}>
                <button
                  className="btn btn-ghost w-full"
                  style={{ fontSize: 12, padding: '7px 12px', borderRadius: 8 }}
                  onClick={() => navigate('/mods')}
                >
                  <Package size={13} />
                  Manage Mods
                </button>
              </div>
            </div>
          )}

          {/* Quick Stats */}
          <div className="glass-panel" style={{ padding: 16, flex: 'none' }}>
            <div style={{ fontSize: 11, fontWeight: 600, letterSpacing: '0.08em', color: 'var(--text-muted)', textTransform: 'uppercase', marginBottom: 12 }}>
              Quick Stats
            </div>
            <InfoRow label="Profiles" value={String(profiles.length)} />
            <InfoRow label="Accounts" value={String(accounts.length)} />
          </div>

          {/* Quick Links */}
          <div className="glass-panel" style={{ padding: 16, flex: 1, minHeight: 0 }}>
            <div style={{ fontSize: 11, fontWeight: 600, letterSpacing: '0.08em', color: 'var(--text-muted)', textTransform: 'uppercase', marginBottom: 12 }}>
              Quick Access
            </div>
            {[
              { icon: Package, label: 'Browse Mods', path: '/mods' },
              { icon: Zap, label: 'Optimization', path: '/optimization' },
              { icon: User, label: 'Skin Studio', path: '/skin-studio' },
              { icon: Server, label: 'Resource Packs', path: '/resource-packs' },
            ].map(({ icon: Icon, label, path }) => (
              <button
                key={path}
                onClick={() => navigate(path)}
                style={{
                  width: '100%',
                  padding: '9px 10px',
                  display: 'flex',
                  alignItems: 'center',
                  gap: 10,
                  background: 'transparent',
                  border: 'none',
                  borderRadius: 8,
                  color: 'var(--text-secondary)',
                  fontSize: 13,
                  cursor: 'pointer',
                  transition: 'all 0.15s',
                  marginBottom: 2,
                }}
                onMouseEnter={e => {
                  (e.currentTarget as HTMLButtonElement).style.background = 'rgba(255,255,255,0.05)';
                  (e.currentTarget as HTMLButtonElement).style.color = 'var(--text-primary)';
                }}
                onMouseLeave={e => {
                  (e.currentTarget as HTMLButtonElement).style.background = 'transparent';
                  (e.currentTarget as HTMLButtonElement).style.color = 'var(--text-secondary)';
                }}
              >
                <Icon size={14} />
                {label}
              </button>
            ))}
          </div>
        </motion.div>
      </div>
    </div>
  );
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between" style={{ marginBottom: 8 }}>
      <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{label}</span>
      <span style={{ fontSize: 12, fontWeight: 500, color: 'var(--text-secondary)' }}>{value}</span>
    </div>
  );
}
