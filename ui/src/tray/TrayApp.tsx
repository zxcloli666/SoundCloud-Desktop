import { type MouseEvent, useEffect } from 'react';
import { rpc, useSlice } from '../core';

function stockOpacity(perfMode: string | undefined): number {
  return perfMode === 'light' ? 0.92 : 0.55;
}

function applySurface(opacity: number | null, solid: boolean, perfMode: string | undefined) {
  const stock = stockOpacity(perfMode);
  const alpha = opacity ?? stock;
  const root = document.documentElement;
  root.style.setProperty('--tp-card-fade', String(Math.min(1, alpha / stock)));
  root.style.setProperty('--tp-card-fill', String(Math.max(0, (alpha - stock) / (1 - stock))));
  root.toggleAttribute('data-tp-solid', solid);
}

function startDrag(event: MouseEvent) {
  if (event.button === 0 && event.detail === 1) {
    void rpc('tray.start_drag').catch(() => {});
  }
}

function TrackInfo({ urn }: { urn: string }) {
  const track = useSlice(`track:${urn}`, (value) => value);
  const local = useSlice(`local_track:${urn}`, (value) => value);
  const title = track?.title ?? local?.track.title ?? urn;
  const artist = track?.user.username ?? local?.artist ?? local?.track.user.username ?? '';
  return (
    <div className="tray-meta">
      <div className="tray-title">{title}</div>
      {artist && <div className="tray-artist">{artist}</div>}
    </div>
  );
}

export function TrayApp() {
  const trackUrn = useSlice('player.now', (now) => now?.track ?? null);
  const playing = useSlice('player.now', (now) => now?.playing ?? false);
  const opacity = useSlice('settings.desktop', (s) => s?.miniPlayerOpacity ?? null);
  const solid = useSlice('settings.desktop', (s) => s?.miniPlayerSolid ?? false);
  const perfMode = useSlice('settings.desktop', (s) => s?.perfMode);

  useEffect(() => {
    applySurface(opacity, solid, perfMode);
  }, [opacity, solid, perfMode]);

  useEffect(() => {
    const report = () => {
      void rpc('tray.report_dpr', { dpr: window.devicePixelRatio || 1 }).catch(() => {});
    };
    report();
    let media: MediaQueryList | null = null;
    const watch = () => {
      media?.removeEventListener('change', onChange);
      media = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      media.addEventListener('change', onChange);
    };
    const onChange = () => {
      report();
      watch();
    };
    watch();
    return () => {
      media?.removeEventListener('change', onChange);
    };
  }, []);

  return (
    <div className="tray-shell" data-ui="tray" data-playing={playing ? 'true' : 'false'}>
      <div className="tray-bar">
        <div className="tray-drag" onMouseDown={startDrag}>
          Mini Player
        </div>
        <button
          type="button"
          className="tray-close"
          aria-label="Close"
          onClick={() => void rpc('tray.hide_popover').catch(() => {})}
        >
          &#10005;
        </button>
      </div>
      {trackUrn ? (
        <TrackInfo urn={trackUrn} />
      ) : (
        <div className="tray-meta">
          <div className="tray-title">Not playing</div>
        </div>
      )}
      <div className="tray-controls">
        <button
          type="button"
          className="tray-btn"
          onClick={() => void rpc('player.prev').catch(() => {})}
        >
          Prev
        </button>
        <button
          type="button"
          className="tray-btn"
          onClick={() => void rpc('player.toggle').catch(() => {})}
        >
          {playing ? 'Pause' : 'Play'}
        </button>
        <button
          type="button"
          className="tray-btn"
          onClick={() => void rpc('player.next').catch(() => {})}
        >
          Next
        </button>
      </div>
    </div>
  );
}
