import { Component, ReactNode } from 'react';

export class ErrorBoundary extends Component<{ children: ReactNode }, { error: Error | null }> {
  state = { error: null as Error | null };
  static getDerivedStateFromError(error: Error) { return { error }; }
  render() {
    if (!this.state.error) return this.props.children;
    return (
      <div style={{ padding: 32, color: '#f87171', fontFamily: 'monospace', fontSize: 13, userSelect: 'text', overflow: 'auto' }}>
        <div style={{ fontWeight: 700, marginBottom: 8 }}>NEXORA UI error</div>
        <pre style={{ whiteSpace: 'pre-wrap' }}>{this.state.error.stack || String(this.state.error)}</pre>
      </div>
    );
  }
}
