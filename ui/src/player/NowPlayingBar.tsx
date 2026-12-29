import { memo, type MouseEvent as ReactMouseEvent, useEffect, useRef, useState } from 'react';
import {
  isPageVisible,
  MOBILE_DOCK_SPACE,
  rpc,
  subscribeVisibility,
  useMobileUi,
  useSlice,
} from '../core';
import type { AmbientSceneView, PlayerLoadView, PlayerNow } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import * as socket from '../core/socket';
import * as store from '../core/store';
import { sidebarWidth, useSidebarCollapsed } from '../shell/SidebarChrome';
import { imageProxyUrl, useReducedMotion } from '../ui';
import { useLayoutContextMenu } from './LayoutContextMenu';
import { MobileNowPlaying } from './MobileNowPlaying';
import { MobilePlayerBar } from './MobilePlayerBar';
import { DockLoadRing } from './PlayerLoad';
import { PlayerSeek } from './PlayerSeek';
import { PlayerTrack } from './PlayerTrack';
import { PlayerTransportRow, PlayerZone, PlayerZoneBoard } from './PlayerZones';
import './NowPlayingBar.css';
import './PlayerParts.css';

function sameAmbient(a: AmbientSceneView | undefined, b: AmbientSceneView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.live === b.live && a.cover_raw === b.cover_raw;
}

const NowPlayingGlow = memo(function NowPlayingGlow() {
  const reduced = useReducedMotion();
  const scene = useSlice('ui.scene_ambient', (s) => s, sameAmbient);
  const cover = scene?.live && !reduced ? imageProxyUrl(scene.cover_raw, 't200x200') : null;
  if (!cover) return null;
  return (
    <div className="npb-bg-glow" style={{ backgroundImage: `url(${cover})` }} aria-hidden="true" />
  );
});

export const NowPlayingBar = memo(function NowPlayingBar() {
  const collapsed = useSidebarCollapsed();
  const mobile = useMobileUi();
  const hasTrack = useSlice('ui.player_track', (v) => Boolean(v?.urn));
  const queueOpen = useSlice('ui.shell', (s) => s?.queue_open ?? false);
  const [expanded, setExpanded] = useState(false);
  const [returnToPlayer, setReturnToPlayer] = useState<'opening' | 'closing' | null>(null);
  const dockRef = useRef<HTMLDivElement | null>(null);
  const layoutMenu = useLayoutContextMenu('player');

  useEffect(() => {
    if (!mobile || !hasTrack) {
      setExpanded(false);
      setReturnToPlayer(null);
    }
  }, [mobile, hasTrack]);

  useEffect(() => {
    if (returnToPlayer === 'opening') {
      if (queueOpen) setReturnToPlayer('closing');
      return;
    }
    if (returnToPlayer === 'closing' && !queueOpen) {
      setReturnToPlayer(null);
      if (mobile && hasTrack) setExpanded(true);
    }
  }, [queueOpen, returnToPlayer, mobile, hasTrack]);

  const openQueue = () => {
    setExpanded(false);
    if (queueOpen) {
      setReturnToPlayer('closing');
      return;
    }
    setReturnToPlayer('opening');
    void rpc('ui.toggle_queue').catch(() => {
      setReturnToPlayer(null);
      if (mobile && hasTrack) setExpanded(true);
    });
  };

  const onDockClick = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (!mobile || expanded || !hasTrack) return;
    const target = event.target;
    if (target instanceof Element && target.closest('button, [role="slider"], a, input')) return;
    setExpanded(true);
  };

  useEffect(() => {
    const dock = dockRef.current;
    if (!dock) return;
    const syncPlaying = () => {
      const now = store.get('player.now') as PlayerNow | undefined;
      const active = Boolean(now?.playing) && isPageVisible();
      dock.dataset.playing = active ? 'true' : 'false';
    };
    const syncLoading = () => {
      const load = store.get('ui.player_load') as PlayerLoadView | undefined;
      dock.classList.toggle('is-loading', load?.percent != null);
    };
    syncPlaying();
    syncLoading();
    const stop = store.listen('player.now', syncPlaying);
    const release = socket.hold('player.now');
    const stopLoad = store.listen('ui.player_load', syncLoading);
    const releaseLoad = socket.hold('ui.player_load');
    const stopVisibility = subscribeVisibility(syncPlaying);
    return () => {
      stop();
      release();
      stopLoad();
      releaseLoad();
      stopVisibility();
    };
  }, []);

  useEffect(() => {
    const dock = dockRef.current;
    if (!dock) return;
    let last = '';
    const apply = (rawHeight: number) => {
      const h = Math.round(rawHeight + (mobile ? MOBILE_DOCK_SPACE : 24));
      const next = `${h}px`;
      if (next === last) return;
      const style = document.documentElement.style;
      const current = style.getPropertyValue('--dock-height');
      if (!current && h === 110) {
        last = next;
        return;
      }
      if (current !== next) {
        style.setProperty('--dock-height', next);
      }
      last = next;
    };
    const ro = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const boxHeight = entry.borderBoxSize?.[0]?.blockSize ?? entry.contentRect.height;
      if (boxHeight > 0) apply(boxHeight);
    });
    ro.observe(dock);
    return () => ro.disconnect();
  }, [mobile]);

  return (
    <>
      <div
        className="npb"
        data-ui="player"
        style={mobile ? undefined : { left: sidebarWidth(collapsed), right: 'var(--right-dock)' }}
      >
        <NowPlayingGlow />

        <div
          ref={dockRef}
          className="npb-dock"
          data-playing="false"
          onClick={mobile ? onDockClick : undefined}
          onContextMenu={(e) => {
            if ((e.target as HTMLElement).closest('.npb-meta')) return;
            layoutMenu.onContextMenu(e);
          }}
        >
          <div className="npb-glass" />
          <DockLoadRing />

          {mobile ? (
            <MobilePlayerBar onExpand={() => setExpanded(true)} />
          ) : (
            <div className="npb-content">
              <PlayerZoneBoard surface="player">
                <div className="npb-row">
                  <div className="npb-left">
                    <ProfileScope id="player-track">
                      <PlayerTrack />
                    </ProfileScope>
                    <ProfileScope id="player-reactions">
                      <PlayerZone surface="player" zone="left" className="npb-track-btns" />
                    </ProfileScope>
                  </div>

                  <ProfileScope id="player-transport">
                    <PlayerTransportRow surface="player" />
                  </ProfileScope>

                  <div className="npb-right">
                    <ProfileScope id="player-tools">
                      <PlayerZone surface="player" zone="right" className="npb-tool-btns" />
                    </ProfileScope>
                  </div>
                </div>
              </PlayerZoneBoard>

              <ProfileScope id="player-seek">
                <PlayerSeek />
              </ProfileScope>
            </div>
          )}
        </div>
        {layoutMenu.menu}
      </div>
      {mobile && (
        <MobileNowPlaying
          open={expanded}
          onClose={() => setExpanded(false)}
          onOpenQueue={openQueue}
        />
      )}
    </>
  );
});
