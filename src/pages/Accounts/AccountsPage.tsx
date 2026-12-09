import { useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { invoke } from '@tauri-apps/api/core';
import { openUrl } from '@tauri-apps/plugin-opener';
import toast from 'react-hot-toast';
import {
  Plus, Trash2, Check, User, Globe, WifiOff,
  Shield, LogIn, Eye, EyeOff, AlertCircle, X
} from 'lucide-react';
import { useStore } from '../../services/store';

type AuthTab = 'microsoft' | 'elyby' | 'offline';

export function AccountsPage() {
  const { accounts, activeAccount, loadAccounts, setActiveAccount } = useStore();
  const [activeTab, setActiveTab] = useState<AuthTab>('microsoft');
  const [showAddModal, setShowAddModal] = useState(false);
  
  // Form state
  const [elybyUser, setElybyUser] = useState('');
  const [elybyPass, setElybyPass] = useState('');
  const [showPass, setShowPass] = useState(false);
  const [offlineUser, setOfflineUser] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [authUrl, setAuthUrl] = useState('');
  const [msCode, setMsCode] = useState('');
  const [msStep, setMsStep] = useState<'start' | 'code'>('start');

  const handleMicrosoftStart = async () => {
    setIsLoading(true);
    try {
      const result: any = await invoke('microsoft_auth_start');
      if (result.auth_url) {
        setAuthUrl(result.auth_url);
        setMsStep('code');
        await openUrl(result.auth_url);
      }
    } catch (err: any) {
      toast.error(err.toString());
    } finally {
      setIsLoading(false);
    }
  };

  const handleMicrosoftComplete = async () => {
    if (!msCode.trim()) {
      toast.error('Enter the authorization code');
      return;
    }
    setIsLoading(true);
    try {
      const result: any = await invoke('microsoft_auth_complete', { code: msCode.trim() });
      if (result.success) {
        toast.success(`Logged in as ${result.account.username}`);
        await loadAccounts();
        setShowAddModal(false);
        resetForm();
      } else {
        toast.error(result.error || 'Authentication failed');
      }
    } catch (err: any) {
      toast.error(err.toString());
    } finally {
      setIsLoading(false);
    }
  };

  const handleElybyLogin = async () => {
    if (!elybyUser || !elybyPass) {
      toast.error('Enter your Ely.by credentials');
      return;
    }
    setIsLoading(true);
    try {
      const result: any = await invoke('elyby_login', { username: elybyUser, password: elybyPass });
      if (result.success) {
        toast.success(`Logged in as ${result.account.username}`);
        await loadAccounts();
        setShowAddModal(false);
        resetForm();
      } else {
        toast.error(result.error || 'Login failed');
      }
    } catch (err: any) {
      toast.error(err.toString());
    } finally {
      setIsLoading(false);
    }
  };

  const handleOfflineLogin = async () => {
    if (!offlineUser.trim()) {
      toast.error('Enter a username');
      return;
    }
    setIsLoading(true);
    try {
      const result: any = await invoke('offline_login', { username: offlineUser.trim(), skinPath: null });
      if (result.success) {
        toast.success(`Created offline profile: ${result.account.username}`);
        await loadAccounts();
        setShowAddModal(false);
        resetForm();
      } else {
        toast.error(result.error || 'Failed to create offline profile');
      }
    } catch (err: any) {
      toast.error(err.toString());
    } finally {
      setIsLoading(false);
    }
  };

  const handleDelete = async (id: string, name: string) => {
    try {
      await invoke('logout_account', { accountId: id });
      toast.success(`Removed ${name}`);
      await loadAccounts();
    } catch (err: any) {
      toast.error(err.toString());
    }
  };

  const resetForm = () => {
    setElybyUser(''); setElybyPass(''); setOfflineUser('');
    setMsCode(''); setMsStep('start'); setAuthUrl('');
    setShowPass(false);
  };

  const getAccountIcon = (type: string) => {
    switch (type) {
      case 'microsoft': return <Globe size={16} />;
      case 'elyby': return <Shield size={16} />;
      default: return <WifiOff size={16} />;
    }
  };

  const getAccountLabel = (type: string) => {
    switch (type) {
      case 'microsoft': return 'Microsoft';
      case 'elyby': return 'Ely.by';
      default: return 'Offline';
    }
  };

  return (
    <div style={{ height: '100%', padding: 'var(--content-padding)', overflow: 'hidden', display: 'flex', flexDirection: 'column', gap: 24 }}>
      {/* Header */}
      <div className="flex items-center justify-between flex-shrink-0">
        <div>
          <h1 style={{ fontSize: 24, fontWeight: 700, color: 'var(--text-primary)' }}>Accounts</h1>
          <p style={{ fontSize: 13, color: 'var(--text-muted)', marginTop: 4 }}>
            Manage your Minecraft accounts
          </p>
        </div>
        <button
          className="btn btn-primary flex items-center gap-sm"
          onClick={() => setShowAddModal(true)}
        >
          <Plus size={16} />
          Add Account
        </button>
      </div>

      {/* Account List */}
      <div className="flex-1 overflow-y-auto" style={{ minHeight: 0 }}>
        {accounts.length === 0 ? (
          <EmptyState onAdd={() => setShowAddModal(true)} />
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
            {accounts.map((account, i) => (
              <motion.div
                key={account.id}
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ delay: i * 0.05 }}
                className="glass-panel"
                style={{
                  padding: '16px 20px',
                  display: 'flex',
                  alignItems: 'center',
                  gap: 16,
                  border: account.is_active ? '1px solid rgba(255,255,255,0.18)' : undefined,
                }}
              >
                {/* Avatar */}
                <div style={{
                  width: 48,
                  height: 48,
                  borderRadius: 12,
                  background: 'rgba(255,255,255,0.08)',
                  border: '1px solid rgba(255,255,255,0.10)',
                  overflow: 'hidden',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  flexShrink: 0,
                }}>
                  <img
                    src={`https://mc-heads.net/avatar/${account.uuid}/48`}
                    alt={account.username}
                    style={{ width: '100%', height: '100%', imageRendering: 'pixelated' }}
                    onError={(e) => {
                      (e.target as HTMLImageElement).style.display = 'none';
                    }}
                  />
                  <User size={20} style={{ color: 'rgba(255,255,255,0.3)', display: 'none' }} />
                </div>

                {/* Info */}
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div style={{ fontSize: 16, fontWeight: 600, color: 'var(--text-primary)' }}>
                    {account.username}
                  </div>
                  <div className="flex items-center gap-sm" style={{ marginTop: 4 }}>
                    <span className="badge badge-default flex items-center gap-xs">
                      {getAccountIcon(account.account_type)}
                      {getAccountLabel(account.account_type)}
                    </span>
                    {account.email && (
                      <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{account.email}</span>
                    )}
                  </div>
                </div>

                {/* Active Badge */}
                {account.is_active && (
                  <span className="badge badge-success flex items-center gap-xs">
                    <Check size={10} />
                    Active
                  </span>
                )}

                {/* Actions */}
                <div className="flex items-center gap-sm">
                  {!account.is_active && (
                    <button
                      className="btn btn-ghost btn-sm"
                      onClick={() => setActiveAccount(account.id)}
                    >
                      <LogIn size={13} />
                      Select
                    </button>
                  )}
                  <button
                    className="btn btn-danger btn-sm btn-icon"
                    onClick={() => handleDelete(account.id, account.username)}
                    title="Remove account"
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              </motion.div>
            ))}
          </div>
        )}
      </div>

      {/* Add Account Modal */}
      <AnimatePresence>
        {showAddModal && (
          <div className="modal-overlay" onClick={e => e.target === e.currentTarget && setShowAddModal(false)}>
            <motion.div
              className="modal-content"
              style={{ width: 480, padding: 0 }}
            >
              {/* Header */}
              <div style={{
                padding: '24px 24px 0',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'space-between',
              }}>
                <h2 style={{ fontSize: 18, fontWeight: 700 }}>Add Account</h2>
                <button
                  className="btn btn-ghost btn-icon"
                  onClick={() => { setShowAddModal(false); resetForm(); }}
                >
                  <X size={16} />
                </button>
              </div>

              {/* Tabs */}
              <div className="flex" style={{ padding: '16px 24px 0', gap: 8 }}>
                {(['microsoft', 'elyby', 'offline'] as AuthTab[]).map(tab => (
                  <button
                    key={tab}
                    onClick={() => { setActiveTab(tab); resetForm(); }}
                    style={{
                      flex: 1,
                      padding: '8px 12px',
                      borderRadius: 'var(--radius-md)',
                      border: activeTab === tab ? '1px solid rgba(255,255,255,0.18)' : '1px solid transparent',
                      background: activeTab === tab ? 'rgba(255,255,255,0.08)' : 'transparent',
                      color: activeTab === tab ? 'var(--text-primary)' : 'var(--text-muted)',
                      fontSize: 13,
                      fontWeight: 500,
                      cursor: 'pointer',
                      transition: 'all 0.15s',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      gap: 6,
                    }}
                  >
                    {tab === 'microsoft' && <Globe size={13} />}
                    {tab === 'elyby' && <Shield size={13} />}
                    {tab === 'offline' && <WifiOff size={13} />}
                    {tab.charAt(0).toUpperCase() + tab.slice(1)}
                  </button>
                ))}
              </div>

              {/* Content */}
              <div style={{ padding: 24 }}>
                {activeTab === 'microsoft' && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
                    {msStep === 'start' ? (
                      <>
                        <div style={{ fontSize: 13, color: 'var(--text-secondary)', lineHeight: 1.6 }}>
                          Sign in with your Microsoft account that owns Minecraft Java Edition.
                          A browser window will open for authentication.
                        </div>
                        <div style={{
                          padding: 12,
                          background: 'rgba(96,165,250,0.08)',
                          border: '1px solid rgba(96,165,250,0.15)',
                          borderRadius: 'var(--radius-sm)',
                          color: 'var(--color-info)',
                          fontSize: 12,
                          display: 'flex',
                          gap: 8,
                        }}>
                          <AlertCircle size={14} style={{ flexShrink: 0, marginTop: 1 }} />
                          <span>Requires a licensed copy of Minecraft Java Edition. License verification is performed by Microsoft.</span>
                        </div>
                        <button
                          className="btn btn-primary"
                          onClick={handleMicrosoftStart}
                          disabled={isLoading}
                          style={{ padding: '12px 20px' }}
                        >
                          {isLoading ? <span className="spinner" /> : <Globe size={16} />}
                          Open Microsoft Login
                        </button>
                      </>
                    ) : (
                      <>
                        <div style={{ fontSize: 13, color: 'var(--text-secondary)', lineHeight: 1.6 }}>
                          Complete sign-in in the browser window, then paste the authorization code below.
                          The code appears in the URL after login (after <code>code=</code>).
                        </div>
                        <div>
                          <label style={{ fontSize: 12, color: 'var(--text-muted)', display: 'block', marginBottom: 6 }}>
                            Authorization Code
                          </label>
                          <input
                            className="input"
                            value={msCode}
                            onChange={e => setMsCode(e.target.value)}
                            placeholder="Paste code here..."
                            style={{ userSelect: 'text' }}
                          />
                        </div>
                        <div className="flex gap-sm">
                          <button className="btn btn-ghost flex-1" onClick={() => setMsStep('start')}>
                            Back
                          </button>
                          <button
                            className="btn btn-primary flex-1"
                            onClick={handleMicrosoftComplete}
                            disabled={isLoading || !msCode}
                          >
                            {isLoading ? <span className="spinner" /> : null}
                            Verify & Login
                          </button>
                        </div>
                      </>
                    )}
                  </div>
                )}

                {activeTab === 'elyby' && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
                    <div>
                      <label style={{ fontSize: 12, color: 'var(--text-muted)', display: 'block', marginBottom: 6 }}>
                        Ely.by Email or Username
                      </label>
                      <input
                        className="input"
                        value={elybyUser}
                        onChange={e => setElybyUser(e.target.value)}
                        placeholder="your@email.com"
                        style={{ userSelect: 'text' }}
                        type="email"
                      />
                    </div>
                    <div>
                      <label style={{ fontSize: 12, color: 'var(--text-muted)', display: 'block', marginBottom: 6 }}>
                        Password
                      </label>
                      <div style={{ position: 'relative' }}>
                        <input
                          className="input"
                          value={elybyPass}
                          onChange={e => setElybyPass(e.target.value)}
                          placeholder="••••••••"
                          type={showPass ? 'text' : 'password'}
                          style={{ userSelect: 'text', paddingRight: 40 }}
                          onKeyDown={e => e.key === 'Enter' && handleElybyLogin()}
                        />
                        <button
                          onClick={() => setShowPass(!showPass)}
                          style={{
                            position: 'absolute', right: 10, top: '50%', transform: 'translateY(-50%)',
                            background: 'none', border: 'none', cursor: 'pointer', color: 'var(--text-muted)',
                          }}
                        >
                          {showPass ? <EyeOff size={15} /> : <Eye size={15} />}
                        </button>
                      </div>
                    </div>
                    <button
                      className="btn btn-primary"
                      onClick={handleElybyLogin}
                      disabled={isLoading || !elybyUser || !elybyPass}
                      style={{ padding: '12px 20px' }}
                    >
                      {isLoading ? <span className="spinner" /> : <LogIn size={16} />}
                      Sign In to Ely.by
                    </button>
                  </div>
                )}

                {activeTab === 'offline' && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
                    <div style={{
                      padding: 12,
                      background: 'rgba(251,191,36,0.08)',
                      border: '1px solid rgba(251,191,36,0.15)',
                      borderRadius: 'var(--radius-sm)',
                      color: 'var(--color-warning)',
                      fontSize: 12,
                      display: 'flex',
                      gap: 8,
                    }}>
                      <AlertCircle size={14} style={{ flexShrink: 0, marginTop: 1 }} />
                      <span>Offline mode does not provide a license. Online servers that require authentication will reject this profile.</span>
                    </div>
                    <div>
                      <label style={{ fontSize: 12, color: 'var(--text-muted)', display: 'block', marginBottom: 6 }}>
                        Username (3–16 characters, letters/numbers/_)
                      </label>
                      <input
                        className="input"
                        value={offlineUser}
                        onChange={e => setOfflineUser(e.target.value)}
                        placeholder="Steve"
                        maxLength={16}
                        style={{ userSelect: 'text' }}
                        onKeyDown={e => e.key === 'Enter' && handleOfflineLogin()}
                      />
                    </div>
                    <button
                      className="btn btn-primary"
                      onClick={handleOfflineLogin}
                      disabled={isLoading || offlineUser.length < 3}
                      style={{ padding: '12px 20px' }}
                    >
                      {isLoading ? <span className="spinner" /> : <User size={16} />}
                      Create Offline Profile
                    </button>
                  </div>
                )}
              </div>
            </motion.div>
          </div>
        )}
      </AnimatePresence>
    </div>
  );
}

function EmptyState({ onAdd }: { onAdd: () => void }) {
  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      style={{
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        justifyContent: 'center',
        height: 300,
        gap: 16,
      }}
    >
      <div style={{
        width: 64,
        height: 64,
        borderRadius: 20,
        background: 'rgba(255,255,255,0.05)',
        border: '1px solid rgba(255,255,255,0.08)',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
      }}>
        <User size={28} style={{ color: 'rgba(255,255,255,0.2)' }} />
      </div>
      <div style={{ textAlign: 'center' }}>
        <div style={{ fontSize: 16, fontWeight: 600, color: 'var(--text-secondary)' }}>No accounts added</div>
        <div style={{ fontSize: 13, color: 'var(--text-muted)', marginTop: 4 }}>
          Add a Microsoft, Ely.by, or Offline account to get started
        </div>
      </div>
      <button className="btn btn-primary" onClick={onAdd}>
        <Plus size={16} />
        Add Account
      </button>
    </motion.div>
  );
}
