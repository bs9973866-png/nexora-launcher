export function SkinStudioPage() {
  return (
    <div style={{ height: '100%', display: 'flex', alignItems: 'center', justifyContent: 'center', padding: 32 }}>
      <div className="glass-panel" style={{ padding: 32, maxWidth: 480, textAlign: 'center' }}>
        <h1 style={{ fontSize: 22, fontWeight: 700 }}>Skin Studio</h1>
        <p style={{ fontSize: 13, color: 'var(--text-secondary)', marginTop: 10 }}>
          Not implemented yet. Planned: 3D viewer, animations, import/export and library. See DEVELOPMENT_STATUS.md.
        </p>
      </div>
    </div>
  );
}
