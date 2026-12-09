import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import toast from 'react-hot-toast';
import { Save } from 'lucide-react';
import { useStore, Settings } from '../../services/store';

export function SettingsPage() {
  const { settings, loadSettings } = useStore();
  const [s, setS] = useState<Settings | null>(settings);
  const [javas, setJavas] = useState<string[]>([]);
  useEffect(() => setS(settings), [settings]);
  useEffect(() => { invoke<string[]>('detect_java').then(setJavas).catch(() => {}); }, []);
  if (!s) return null;
  const set = <K extends keyof Settings>(k: K, v: Settings[K]) => setS({ ...s, [k]: v });
  const save = async () => { await invoke('save_settings', { settings: s }); await loadSettings(); toast.success('Settings saved'); };

  const Row = ({ label, children }: { label: string; children: React.ReactNode }) => (
    <div className="flex items-center justify-between" style={{ padding: '10px 0', gap: 16 }}>
      <span style={{ fontSize: 13, color: 'var(--text-secondary)' }}>{label}</span><div style={{ width: 320 }}>{children}</div>
    </div>);

  return (
    <div className="overflow-y-auto" style={{ height: '100%', padding: 'var(--content-padding)' }}>
      <div className="flex items-center justify-between" style={{ marginBottom: 20 }}>
        <h1 style={{ fontSize: 24, fontWeight: 700 }}>Settings</h1>
        <button className="btn btn-primary" onClick={save}><Save size={14} /> Save</button>
      </div>
      <div className="glass-panel" style={{ padding: '8px 20px', marginBottom: 16 }}>
        <Row label={`Default max RAM: ${s.default_max_ram} MB`}><input type="range" min={1024} max={32768} step={512} value={s.default_max_ram} onChange={e => set('default_max_ram', +e.target.value)} style={{ width: '100%' }} /></Row>
        <Row label="Java path">
          <input className="input" list="javas" value={s.custom_java_path ?? ''} placeholder="auto-detect" onChange={e => set('custom_java_path', e.target.value || undefined)} />
          <datalist id="javas">{javas.map(j => <option key={j} value={j} />)}</datalist>
        </Row>
        <Row label="Extra JVM arguments"><input className="input" value={s.custom_jvm_args ?? ''} onChange={e => set('custom_jvm_args', e.target.value || undefined)} /></Row>
        <Row label="Game directory"><input className="input" value={s.game_dir_override ?? ''} placeholder="default .minecraft" onChange={e => set('game_dir_override', e.target.value || undefined)} /></Row>
        <Row label="Resolution">
          <div className="flex gap-sm"><input className="input" type="number" value={s.game_resolution_width} onChange={e => set('game_resolution_width', +e.target.value)} />
            <input className="input" type="number" value={s.game_resolution_height} onChange={e => set('game_resolution_height', +e.target.value)} /></div>
        </Row>
        <Row label="Fullscreen"><input type="checkbox" checked={s.fullscreen} onChange={e => set('fullscreen', e.target.checked)} /></Row>
        <Row label="Concurrent downloads"><input className="input" type="number" min={1} max={16} value={s.concurrent_downloads} onChange={e => set('concurrent_downloads', +e.target.value)} /></Row>
        <Row label="Show snapshots"><input type="checkbox" checked={s.show_snapshots} onChange={e => set('show_snapshots', e.target.checked)} /></Row>
        <Row label="Animations"><input type="checkbox" checked={s.animations} onChange={e => set('animations', e.target.checked)} /></Row>
        <Row label="Language">
          <select className="input" value={s.language} onChange={e => set('language', e.target.value)}><option value="en">English</option><option value="ru">Русский</option></select>
        </Row>
      </div>
      <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>Note: several of these settings are stored but not yet wired into the launch command (see DEVELOPMENT_STATUS.md).</div>
    </div>
  );
}
