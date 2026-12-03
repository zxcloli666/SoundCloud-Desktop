import { memo, useEffect, useRef } from 'react';
import { useSlice } from '../core';
import type { PlayerNow } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import * as socket from '../core/socket';
import * as store from '../core/store';
import { sidebarWidth, useSidebarCollapsed } from '../shell/SidebarChrome';
import { PlayerReactions } from './PlayerReactions';
import { PlayerSeek } from './PlayerSeek';
import { PlayerTools } from './PlayerTools';
import { PlayerTrack } from './PlayerTrack';
import { PlayerTransport } from './PlayerTransport';
import './NowPlayingBar.css';
import './PlayerParts.css';

const DockLoadRingForTrack = memo(function DockLoadRingForTrack({ urn }: { urn: string }) {
  const progress = useSlice(`download:${urn}`, (d) =>
    d && d.progress > 0 && d.progress < 1 ? d.progress : null,
  );
  if (progress === null) return null;
  const offset = 100 - Math.max(2, Math.min(100, progress * 100));
  return (
    <svg className="npb-loadring" aria-hidden="true">
      <rect className="npb-loadring-track" pathLength={100} />
      <rect className="npb-loadring-fill" pathLength={100} style={{ strokeDashoffset: offset }} />
    </svg>
  );
});

const DockLoadRing = memo(function DockLoadRing() {
  const urn = useSlice('ui.player_track', (v) => v?.urn ?? null);
  if (!urn) return null;
  return <DockLoadRingForTrack urn={urn} />;
});

export const NowPlayingBar = memo(function NowPlayingBar() {
  const collapsed = useSidebarCollapsed();
  const dockRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const dock = dockRef.current;
    if (!dock) return;
    const syncPlaying = () => {
      const now = store.get('player.now') as PlayerNow | undefined;
      const active = Boolean(now?.playing) && document.visibilityState !== 'hidden';
      dock.dataset.playing = active ? 'true' : 'false';
    };
    syncPlaying();
    const stop = store.listen('player.now', syncPlaying);
    const release = socket.hold('player.now');
    document.addEventListener('visibilitychange', syncPlaying);
    return () => {
      stop();
      release();
      document.removeEventListener('visibilitychange', syncPlaying);
    };
  }, []);

  useEffect(() => {
    const dock = dockRef.current;
    if (!dock) return;
    const measure = () => {
      const h = Math.round(dock.getBoundingClientRect().height + 24);
      document.documentElement.style.setProperty('--dock-height', `${h}px`);
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(dock);
    return () => ro.disconnect();
  }, []);

  return (
    <div
      className="npb"
      data-ui="player"
      style={{ left: sidebarWidth(collapsed), right: 'var(--right-dock)' }}
    >
      <div ref={dockRef} className="npb-dock" data-playing="false">
        <div className="npb-glass" />
        <DockLoadRing />

        <div className="npb-content">
          <div className="npb-row">
            <div className="npb-left">
              <ProfileScope id="player-track">
                <PlayerTrack />
              </ProfileScope>
              <ProfileScope id="player-reactions">
                <PlayerReactions />
              </ProfileScope>
            </div>

            <ProfileScope id="player-transport">
              <PlayerTransport />
            </ProfileScope>

            <div className="npb-right">
              <ProfileScope id="player-tools">
                <PlayerTools />
              </ProfileScope>
            </div>
          </div>

          <ProfileScope id="player-seek">
            <PlayerSeek />
          </ProfileScope>
        </div>
      </div>
    </div>
  );
});
