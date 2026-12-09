import { useEffect, useState } from 'react';
import { motion } from 'framer-motion';
import { invoke } from '@tauri-apps/api/core';
import toast from 'react-hot-toast';
import { Zap, Check, X, Loader, Package } from 'lucide-react';
import { useStore } from '../../services/store';

interface OptMod {
  project_id: string; name: string; description: string; icon_url?: string;
  is_available: boolean; available_version?: string; category: string;
}
const PROFILES = [
  { id: 'MAX_FPS', label: 'MAX FPS' },
  { id: 'BALANCED', label: 'BALANCED' },
  { id: 'QUALITY', label: 'QUALITY' },
  { id: 'LOW_END', label: 'LOW END PC' },
];

export function OptimizationPage() {
  const { activeProfile, loadProfiles } = useStore();
  const [preset, setPreset] = useState('BALANCED');
  const [mods, setMods] = useState<OptMod[]>([]);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [loading, setLoading] = useState(false);
  const [installing, setInstalling] = useState(false);

  const supported = activeProfile && ['fabric', 'quilt'].includes(activeProfile.loader);

  useEffect(() => {
    if (!activeProfile || !supported) { setMods([]); return; }
    setLoading(true);
    invoke<{ mods: OptMod[] }>('get_optimization_mods', {
      mcVersion: activeProfile.version, loader: activeProfile.loader, profile: preset,
    }).then(r => {
      setMods(r.mods);
      setSelected(new Set(r.mods.filter(m => m.is_available).map(m => m.project_id)));
    }).catch(e => toast.error(String(e))).finally(() => setLoading(false));
  }, [activeProfile?.id, activeProfile?.version, activeProfile?.loader, preset]);

  const toggle = (id: string) => setSelected(s => { const n = new Set(s); n.has(id) ? n.delete(id) : n.add(id); return n; });

  const install = async () => {
    if (!activeProfile) return;
    setInstalling(true);
    try {
      const r: any = await invoke('install_optimization_pack', {
        profileId: activeProfile.id, mcVersion: activeProfile.version,
        loader: activeProfile.loader, modSlugs: [...selected],
      });
      toast.success(`Installed ${r.total_installed}${r.total_failed ? `, ${r.total_failed} failed` : ''}`);
      r.failed?.forEach((f: any) => toast.error(`${f.slug}: ${f.error}`));
      loadProfiles();
    } catch (e: any) { toast.error(String(e)); } finally { setInstalling(false); }
  };

  return (
    <div style={{ height: '100%', padding: 'var(--content-padding)', display: 'flex', flexDirection: 'column', gap: 20, overflow: 'hidden' }}>
      <div className="flex items-center justify-between flex-shrink-0">
        <div>
          <h1 style={{ fontSize: 24, fontWeight: 700 }}>Quick Optimization</h1>
          <p style={{ fontSize: 13, color: 'var(--text-muted)', marginTop: 4 }}>
            Compatible performance mods are checked live against Modrinth for {activeProfile ? `Minecraft ${activeProfile.version} (${activeProfile.loader})` : 'your profile'}. Results depend on your hardware.
          </p>
        </div>
        <button className="btn btn-primary" disabled={installing || selected.size === 0 || !supported} onClick={install}>
          {installing ? <Loader size={14} className="animate-spin" /> : <Zap size={14} />} Install selected ({selected.size})
        </button>
      </div>

      <div className="flex gap-sm flex-shrink-0">
        {PROFILES.map(p => (
          <button key={p.id} className={`btn btn-sm ${preset === p.id ? 'btn-primary' : 'btn-ghost'}`} onClick={() => setPreset(p.id)}>{p.label}</button>
        ))}
      </div>

      {!activeProfile ? <Note text="Create a profile in Versions first." />
        : !supported ? <Note text="Optimization packs currently target Fabric/Quilt profiles. Switch the profile loader to Fabric or Quilt (Versions page); Forge/NeoForge versions of these mods are not auto-selected yet." />
        : loading ? <div className="flex items-center justify-center flex-1"><div className="spinner" /></div>
        : (
          <div className="flex-1 overflow-y-auto" style={{ minHeight: 0, display: 'flex', flexDirection: 'column', gap: 8 }}>
            {mods.map((m, i) => (
              <motion.div key={m.project_id} className="glass-panel" initial={{ opacity: 0, x: -10 }} animate={{ opacity: 1, x: 0 }} transition={{ delay: i * 0.03 }}
                style={{ display: 'flex', alignItems: 'center', gap: 14, padding: '12px 16px', opacity: m.is_available ? 1 : 0.5 }}>
                <input type="checkbox" disabled={!m.is_available} checked={selected.has(m.project_id)} onChange={() => toggle(m.project_id)} />
                <div style={{ width: 40, height: 40, borderRadius: 10, overflow: 'hidden', background: 'rgba(255,255,255,0.06)', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
                  {m.icon_url ? <img src={m.icon_url} style={{ width: '100%', height: '100%' }} alt="" /> : <Package size={18} style={{ opacity: 0.3 }} />}
                </div>
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div style={{ fontSize: 14, fontWeight: 600 }}>{m.name} <span className="badge badge-default" style={{ marginLeft: 6 }}>{m.category}</span></div>
                  <div style={{ fontSize: 12, color: 'var(--text-secondary)' }}>{m.description}</div>
                </div>
                {m.is_available
                  ? <span className="badge badge-success"><Check size={10} /> {m.available_version}</span>
                  : <span className="badge badge-error"><X size={10} /> Not available for this version</span>}
              </motion.div>
            ))}
          </div>
        )}
    </div>
  );
}
function Note({ text }: { text: string }) {
  return <div className="glass-panel" style={{ padding: 24, color: 'var(--text-secondary)', fontSize: 14 }}>{text}</div>;
}
