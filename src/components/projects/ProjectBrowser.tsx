import { useCallback, useEffect, useState } from 'react';
import { motion } from 'framer-motion';
import { invoke } from '@tauri-apps/api/core';
import toast from 'react-hot-toast';
import { Search, Download, Check, Loader, Package } from 'lucide-react';
import { useStore } from '../../services/store';

export interface ProjectInfo {
  project_id: string;
  slug: string;
  name: string;
  description: string;
  author: string;
  icon_url?: string;
  downloads: number;
  categories: string[];
  versions: string[];
  latest_version?: string;
}

interface Props {
  title: string;
  subtitle: string;
  projectType: 'mod' | 'shader' | 'resourcepack';
}

const fmt = (n: number) =>
  n >= 1e6 ? `${(n / 1e6).toFixed(1)}M` : n >= 1e3 ? `${(n / 1e3).toFixed(1)}K` : String(n);

export function ProjectBrowser({ title, subtitle, projectType }: Props) {
  const { activeProfile } = useStore();
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<ProjectInfo[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(0);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<Record<string, 'installing' | 'done'>>({});
  const [filterVersion, setFilterVersion] = useState(true);
  const PAGE = 20;

  const search = useCallback(async (p = 0) => {
    setLoading(true);
    try {
      const res: { mods: ProjectInfo[]; total: number } = await invoke('search_mods', {
        query,
        loader: projectType === 'mod' ? activeProfile?.loader !== 'vanilla' ? activeProfile?.loader : null : null,
        mcVersion: filterVersion ? activeProfile?.version ?? null : null,
        category: null,
        source: 'modrinth',
        projectType,
        page: p,
        limit: PAGE,
      });
      setResults(res.mods);
      setTotal(res.total);
      setPage(p);
    } catch (e: any) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }, [query, activeProfile?.id, activeProfile?.version, activeProfile?.loader, filterVersion, projectType]);

  useEffect(() => { const t = setTimeout(() => search(0), 300); return () => clearTimeout(t); }, [search]);

  const install = async (p: ProjectInfo) => {
    if (!activeProfile) { toast.error('Select a profile first'); return; }
    setBusy(b => ({ ...b, [p.project_id]: 'installing' }));
    try {
      await invoke('install_mod', {
        profileId: activeProfile.id,
        projectId: p.project_id,
        versionId: null,
        mcVersion: activeProfile.version,
        loader: activeProfile.loader,
        projectType,
      });
      setBusy(b => ({ ...b, [p.project_id]: 'done' }));
      toast.success(`${p.name} installed`);
    } catch (e: any) {
      setBusy(b => { const n = { ...b }; delete n[p.project_id]; return n; });
      toast.error(String(e));
    }
  };

  return (
    <div style={{ height: '100%', padding: 'var(--content-padding)', display: 'flex', flexDirection: 'column', gap: 20, overflow: 'hidden' }}>
      <div className="flex items-center justify-between flex-shrink-0">
        <div>
          <h1 style={{ fontSize: 24, fontWeight: 700 }}>{title}</h1>
          <p style={{ fontSize: 13, color: 'var(--text-muted)', marginTop: 4 }}>
            {subtitle}
            {activeProfile && ` · Profile: ${activeProfile.name} (${activeProfile.version}${projectType === 'mod' ? `, ${activeProfile.loader}` : ''})`}
          </p>
        </div>
        <label className="flex items-center gap-sm" style={{ fontSize: 12, color: 'var(--text-secondary)', cursor: 'pointer' }}>
          <input type="checkbox" checked={filterVersion} onChange={e => setFilterVersion(e.target.checked)} />
          Only compatible with profile
        </label>
      </div>

      <div style={{ position: 'relative', flexShrink: 0 }}>
        <Search size={15} style={{ position: 'absolute', left: 14, top: '50%', transform: 'translateY(-50%)', color: 'var(--text-muted)' }} />
        <input className="input" style={{ paddingLeft: 38 }} placeholder={`Search ${title.toLowerCase()} on Modrinth…`}
          value={query} onChange={e => setQuery(e.target.value)} />
      </div>

      <div className="flex-1 overflow-y-auto" style={{ minHeight: 0 }}>
        {loading && results.length === 0 ? (
          <div className="flex items-center justify-center" style={{ height: 200 }}><div className="spinner" /></div>
        ) : results.length === 0 ? (
          <div style={{ textAlign: 'center', color: 'var(--text-muted)', padding: 48, fontSize: 14 }}>Nothing found</div>
        ) : (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(320px, 1fr))', gap: 12 }}>
            {results.map((p, i) => (
              <motion.div key={p.project_id} className="card"
                initial={{ opacity: 0, y: 12 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: Math.min(i * 0.03, 0.4) }}
                style={{ display: 'flex', gap: 14, padding: 16 }}>
                <div style={{ width: 56, height: 56, borderRadius: 12, overflow: 'hidden', flexShrink: 0,
                  background: 'rgba(255,255,255,0.06)', border: '1px solid rgba(255,255,255,0.08)',
                  display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
                  {p.icon_url ? <img src={p.icon_url} alt="" style={{ width: '100%', height: '100%', objectFit: 'cover' }} />
                    : <Package size={22} style={{ color: 'rgba(255,255,255,0.25)' }} />}
                </div>
                <div style={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column', gap: 4 }}>
                  <div style={{ fontSize: 14, fontWeight: 600, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>{p.name}</div>
                  <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>by {p.author} · {fmt(p.downloads)} downloads</div>
                  <div style={{ fontSize: 12, color: 'var(--text-secondary)', display: '-webkit-box', WebkitLineClamp: 2, WebkitBoxOrient: 'vertical', overflow: 'hidden' }}>{p.description}</div>
                  <div className="flex items-center justify-between" style={{ marginTop: 6 }}>
                    <span className="badge badge-default">{p.latest_version ?? 'latest'}</span>
                    <button className={`btn btn-sm ${busy[p.project_id] === 'done' ? 'btn-success' : 'btn-primary'}`}
                      disabled={busy[p.project_id] === 'installing'} onClick={() => install(p)}>
                      {busy[p.project_id] === 'installing' ? <Loader size={12} className="animate-spin" />
                        : busy[p.project_id] === 'done' ? <Check size={12} /> : <Download size={12} />}
                      {busy[p.project_id] === 'done' ? 'Installed' : 'Install'}
                    </button>
                  </div>
                </div>
              </motion.div>
            ))}
          </div>
        )}
      </div>

      <div className="flex items-center justify-between flex-shrink-0" style={{ fontSize: 12, color: 'var(--text-muted)' }}>
        <span>{total} results</span>
        <div className="flex gap-sm">
          <button className="btn btn-ghost btn-sm" disabled={page === 0 || loading} onClick={() => search(page - 1)}>Prev</button>
          <button className="btn btn-ghost btn-sm" disabled={(page + 1) * PAGE >= total || loading} onClick={() => search(page + 1)}>Next</button>
        </div>
      </div>
    </div>
  );
}
