import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import toast from 'react-hot-toast';
import { Plus, Trash2, Download, Check, Loader, ShieldCheck } from 'lucide-react';
import { useStore } from '../../services/store';

interface McVersion { id: string; version_type: string; release_time: string; is_installed: boolean; }

export function VersionManagerPage() {
  const { profiles, loadProfiles, setActiveProfile } = useStore();
  const [versions, setVersions] = useState<McVersion[]>([]);
  const [snapshots, setSnapshots] = useState(false);
  const [installing, setInstalling] = useState<string | null>(null);
  const [progress, setProgress] = useState<{ stage: string; progress: number } | null>(null);
  const [form, setForm] = useState({ name: '', version: '', loader: 'vanilla', maxRam: 4096 });

  const load = () => invoke<McVersion[]>('get_versions', { includeSnapshots: snapshots, loaderFilter: null })
    .then(setVersions).catch(e => toast.error(String(e)));
  useEffect(() => { load(); }, [snapshots]);
  useEffect(() => {
    const u = listen<{ stage: string; progress: number }>('install_progress', e => setProgress(e.payload));
    return () => { u.then(f => f()); };
  }, []);

  const install = async (id: string) => {
    setInstalling(id);
    try { await invoke('install_version', { versionId: id, loader: null, loaderVersion: null }); toast.success(`Minecraft ${id} installed`); await load(); }
    catch (e: any) { toast.error(String(e)); } finally { setInstalling(null); setProgress(null); }
  };
  const remove = async (id: string) => { await invoke('delete_version', { versionId: id }); toast.success('Removed'); load(); };
  const verify = async (id: string) => {
    const missing: string[] = await invoke<string[]>('verify_files', { versionId: id }).catch(e => { toast.error(String(e)); return []; });
    missing.length ? toast.error(`Problems: ${missing.join(', ')}`) : toast.success('Client files OK');
  };
  const createProfile = async () => {
    if (!form.name || !form.version) { toast.error('Name and version required'); return; }
    await invoke('create_profile', { input: { name: form.name, version: form.version, loader: form.loader, max_ram: form.maxRam, min_ram: 1024 } });
    setForm({ ...form, name: '' }); await loadProfiles(); toast.success('Profile created');
  };

  return (
    <div style={{ height: '100%', padding: 'var(--content-padding)', display: 'flex', gap: 20, overflow: 'hidden' }}>
      <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 12, minWidth: 0 }}>
        <div className="flex items-center justify-between">
          <h1 style={{ fontSize: 24, fontWeight: 700 }}>Versions</h1>
          <label className="flex items-center gap-sm" style={{ fontSize: 12 }}>
            <input type="checkbox" checked={snapshots} onChange={e => setSnapshots(e.target.checked)} /> Snapshots
          </label>
        </div>
        {progress && installing && (
          <div className="glass-panel" style={{ padding: 12 }}>
            <div style={{ fontSize: 12, marginBottom: 6 }}>{progress.stage}</div>
            <div className="progress-track"><div className="progress-bar" style={{ width: `${progress.progress}%` }} /></div>
          </div>
        )}
        <div className="flex-1 overflow-y-auto" style={{ minHeight: 0, display: 'flex', flexDirection: 'column', gap: 6 }}>
          {versions.map(v => (
            <div key={v.id} className="glass-panel flex items-center justify-between" style={{ padding: '10px 14px' }}>
              <div>
                <span style={{ fontWeight: 600, fontSize: 14 }}>{v.id}</span>
                <span className="badge badge-default" style={{ marginLeft: 8 }}>{v.version_type}</span>
              </div>
              <div className="flex gap-sm">
                {v.is_installed ? (<>
                  <span className="badge badge-success"><Check size={10} /> Installed</span>
                  <button className="btn btn-ghost btn-sm btn-icon" title="Verify" onClick={() => verify(v.id)}><ShieldCheck size={13} /></button>
                  <button className="btn btn-danger btn-sm btn-icon" title="Delete" onClick={() => remove(v.id)}><Trash2 size={13} /></button>
                </>) : (
                  <button className="btn btn-primary btn-sm" disabled={!!installing} onClick={() => install(v.id)}>
                    {installing === v.id ? <Loader size={12} className="animate-spin" /> : <Download size={12} />} Install
                  </button>)}
                <button className="btn btn-ghost btn-sm" onClick={() => setForm(f => ({ ...f, version: v.id }))}>Use</button>
              </div>
            </div>
          ))}
        </div>
      </div>

      <div style={{ width: 300, display: 'flex', flexDirection: 'column', gap: 12, flexShrink: 0 }}>
        <div className="glass-panel" style={{ padding: 16, display: 'flex', flexDirection: 'column', gap: 10 }}>
          <div style={{ fontSize: 12, fontWeight: 600, color: 'var(--text-muted)', textTransform: 'uppercase' }}>New profile</div>
          <input className="input" placeholder="Profile name" value={form.name} onChange={e => setForm({ ...form, name: e.target.value })} />
          <input className="input" placeholder="Minecraft version" value={form.version} onChange={e => setForm({ ...form, version: e.target.value })} />
          <select className="input" value={form.loader} onChange={e => setForm({ ...form, loader: e.target.value })}>
            {['vanilla', 'fabric', 'quilt', 'forge', 'neoforge'].map(l => <option key={l} value={l}>{l}</option>)}
          </select>
          <label style={{ fontSize: 12, color: 'var(--text-secondary)' }}>Max RAM: {form.maxRam} MB
            <input type="range" min={1024} max={16384} step={512} value={form.maxRam} onChange={e => setForm({ ...form, maxRam: +e.target.value })} style={{ width: '100%' }} />
          </label>
          {form.loader !== 'vanilla' && <div style={{ fontSize: 11, color: 'var(--color-warning)' }}>Loader auto-install is not implemented yet: the loader must be installed separately.</div>}
          <button className="btn btn-primary" onClick={createProfile}><Plus size={14} /> Create</button>
        </div>
        <div className="glass-panel flex-1 overflow-y-auto" style={{ padding: 12, minHeight: 0 }}>
          <div style={{ fontSize: 12, fontWeight: 600, color: 'var(--text-muted)', textTransform: 'uppercase', marginBottom: 8 }}>Profiles</div>
          {profiles.map(p => (
            <div key={p.id} className="flex items-center justify-between" style={{ padding: '8px 4px', borderBottom: '1px solid rgba(255,255,255,0.05)' }}>
              <div><div style={{ fontSize: 13, fontWeight: 500 }}>{p.name}</div><div style={{ fontSize: 11, color: 'var(--text-muted)' }}>{p.version} · {p.loader}</div></div>
              {p.is_active ? <span className="badge badge-success">Active</span> : <button className="btn btn-ghost btn-sm" onClick={() => setActiveProfile(p.id)}>Select</button>}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
