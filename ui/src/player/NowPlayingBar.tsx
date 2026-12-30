import {
  memo,
  type MouseEvent as ReactMouseEvent,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';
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
import { MobileNowPlaying, type MobilePullState } from './MobileNowPlaying';
import { MobilePlayerBar } from './MobilePlayerBar';
import { OPEN_MOBILE_PLAYER_EVENT } from './mobileOpen';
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

export const NowPlayingBar = memo(function NowPlayingBar({
  homeHidden = false,
}: {
  homeHidden?: boolean;
} = {}) {
  const collapsed = useSidebarCollapsed();
  const mobile = useMobileUi();
  const hasTrack = useSlice('ui.player_track', (v) => Boolean(v?.urn));
  const [expanded, setExpanded] = useState(false);
  const [pull, setPull] = useState<{ distance: number; state: MobilePullState }>({
    distance: 0,
    state: 'idle',
  });
  const pullRef = useRef(pull);
  pullRef.current = pull;
  const pullTimerRef = useRef<number | null>(null);
  const dockRef = useRef<HTMLDivElement | null>(null);
  const layoutMenu = useLayoutContextMenu('player');

  const schedulePullIdle = useCallback(() => {
    if (pullTimerRef.current !== null) window.clearTimeout(pullTimerRef.current);
    pullTimerRef.current = window.setTimeout(() => {
      pullTimerRef.current = null;
      setPull({ distance: 0, state: 'idle' });
    }, 320);
  }, []);

  const onPull = useCallback(
    (offset: number, phase: 'move' | 'release' | 'cancel') => {
      if (phase === 'move') {
        if (pullTimerRef.current !== null) {
          window.clearTimeout(pullTimerRef.current);
          pullTimerRef.current = null;
        }
        const distance = Math.min(window.innerHeight, Math.max(0, -offset));
        setPull(distance > 0 ? { distance, state: 'dragging' } : { distance: 0, state: 'idle' });
        return;
      }
      if (phase === 'release') {
        const distance = Math.min(window.innerHeight, Math.max(0, -offset));
        const threshold = Math.min(120, window.innerHeight * 0.18);
        if (distance >= threshold) {
          if (pullTimerRef.current !== null) {
            window.clearTimeout(pullTimerRef.current);
            pullTimerRef.current = null;
          }
          setExpanded(true);
          setPull({ distance: 0, state: 'idle' });
        } else if (distance > 0) {
          setPull({ distance, state: 'closing' });
          schedulePullIdle();
        } else {
          setPull({ distance: 0, state: 'idle' });
        }
        return;
      }
      const current = pullRef.current;
      if (current.state === 'dragging' && current.distance > 0) {
        setPull({ distance: current.distance, state: 'closing' });
        schedulePullIdle();
      } else {
        setPull({ distance: 0, state: 'idle' });
      }
    },
    [schedulePullIdle],
  );

  useEffect(() => {
    if (!mobile || !hasTrack) {
      setExpanded(false);
      setPull({ distance: 0, state: 'idle' });
      if (pullTimerRef.current !== null) {
        window.clearTimeout(pullTimerRef.current);
        pullTimerRef.current = null;
      }
    }
  }, [mobile, hasTrack]);

  useEffect(
    () => () => {
      if (pullTimerRef.current !== null) window.clearTimeout(pullTimerRef.current);
    },
    [],
  );

  useEffect(() => {
    if (!mobile || !hasTrack) return;
    const onOpen = () => setExpanded(true);
    window.addEventListener(OPEN_MOBILE_PLAYER_EVENT, onOpen);
    return () => window.removeEventListener(OPEN_MOBILE_PLAYER_EVENT, onOpen);
  }, [mobile, hasTrack]);

  const openQueue = () => {
    void rpc('ui.toggle_queue').catch(() => {});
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
        data-empty={mobile && !hasTrack ? 'true' : undefined}
        data-home-hidden={mobile && hasTrack && homeHidden ? 'true' : undefined}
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
            <MobilePlayerBar onPull={onPull} />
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
      {mobile && hasTrack && (
        <MobileNowPlaying
          open={expanded}
          onClose={() => setExpanded(false)}
          onOpenQueue={openQueue}
          pullDistance={pull.distance}
          pullState={pull.state}
        />
      )}
    </>
  );
});
