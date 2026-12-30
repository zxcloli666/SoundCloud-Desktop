import {
  memo,
  type MouseEvent as ReactMouseEvent,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';
import { MOBILE_DOCK_SPACE, rpc, useSlice } from '../core';
import { useLayoutContextMenu } from './LayoutContextMenu';
import { MobileNowPlaying, type MobilePullState } from './MobileNowPlaying';
import { MobilePlayerBar } from './MobilePlayerBar';
import { OPEN_MOBILE_PLAYER_EVENT } from './mobileOpen';
import { NowPlayingGlow } from './NowPlayingGlow';
import { DockLoadRing } from './PlayerLoad';
import { usePlayerDockHeight, usePlayerDockStatus } from './usePlayerDock';

export const MobileNowPlayingDock = memo(function MobileNowPlayingDock({
  homeHidden = false,
}: {
  homeHidden?: boolean;
}) {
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
  usePlayerDockStatus(dockRef);
  usePlayerDockHeight(dockRef, MOBILE_DOCK_SPACE);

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
    if (hasTrack) return;
    setExpanded(false);
    setPull({ distance: 0, state: 'idle' });
    if (pullTimerRef.current !== null) {
      window.clearTimeout(pullTimerRef.current);
      pullTimerRef.current = null;
    }
  }, [hasTrack]);

  useEffect(
    () => () => {
      if (pullTimerRef.current !== null) window.clearTimeout(pullTimerRef.current);
    },
    [],
  );

  useEffect(() => {
    if (!hasTrack) return;
    const onOpen = () => setExpanded(true);
    window.addEventListener(OPEN_MOBILE_PLAYER_EVENT, onOpen);
    return () => window.removeEventListener(OPEN_MOBILE_PLAYER_EVENT, onOpen);
  }, [hasTrack]);

  const openQueue = () => {
    void rpc('ui.toggle_queue').catch(() => {});
  };

  const onDockClick = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (expanded || !hasTrack) return;
    const target = event.target;
    if (target instanceof Element && target.closest('button, [role="slider"], a, input')) return;
    setExpanded(true);
  };

  return (
    <>
      <div
        className="npb"
        data-ui="player"
        data-empty={!hasTrack ? 'true' : undefined}
        data-home-hidden={hasTrack && homeHidden ? 'true' : undefined}
      >
        <NowPlayingGlow />

        <div
          ref={dockRef}
          className="npb-dock"
          data-playing="false"
          onClick={onDockClick}
          onContextMenu={(e) => {
            if ((e.target as HTMLElement).closest('.npb-meta')) return;
            layoutMenu.onContextMenu(e);
          }}
        >
          <div className="npb-glass" />
          <DockLoadRing />
          <MobilePlayerBar onPull={onPull} />
        </div>
        {layoutMenu.menu}
      </div>
      {hasTrack && (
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
