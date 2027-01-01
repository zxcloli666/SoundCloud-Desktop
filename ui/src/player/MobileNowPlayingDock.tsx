import { memo, type MouseEvent as ReactMouseEvent, useEffect, useRef, useState } from 'react';
import {
  BackgroundScope,
  MOBILE_DOCK_SPACE,
  MOBILE_TAB_BAR_HEIGHT,
  MOBILE_TAB_BAR_MARGIN,
  rpc,
  useSlice,
} from '../core';
import { useLayoutContextMenu } from './LayoutContextMenu';
import { MobileNowPlaying } from './MobileNowPlaying';
import { MobilePlayerBar } from './MobilePlayerBar';
import { OPEN_MOBILE_PLAYER_EVENT } from './mobileOpen';
import { DockLoadRing } from './PlayerLoad';
import { usePlayerDockHeight, usePlayerDockStatus } from './usePlayerDock';
import { usePlayerPull } from './usePlayerPull';

export const MobileNowPlayingDock = memo(function MobileNowPlayingDock({
  homeHidden = false,
}: {
  homeHidden?: boolean;
}) {
  const hasTrack = useSlice('ui.player_track', (v) => Boolean(v?.urn));
  const [expanded, setExpanded] = useState(false);
  const pullRootRef = useRef<HTMLDivElement | null>(null);
  const { pullState, pullDistanceRef, onPull } = usePlayerPull(hasTrack, setExpanded, pullRootRef);
  const dockRef = useRef<HTMLDivElement | null>(null);
  const layoutMenu = useLayoutContextMenu('player');
  const dockHidden = !hasTrack || homeHidden;
  usePlayerDockStatus(dockRef);
  usePlayerDockHeight(
    dockRef,
    MOBILE_DOCK_SPACE,
    dockHidden ? MOBILE_TAB_BAR_HEIGHT + MOBILE_TAB_BAR_MARGIN : null,
  );

  useEffect(() => {
    if (hasTrack) return;
    setExpanded(false);
  }, [hasTrack]);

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
      <BackgroundScope.Provider value={true}>
        <div
          className="npb"
          data-ui="player"
          data-empty={!hasTrack ? 'true' : undefined}
          data-home-hidden={hasTrack && homeHidden ? 'true' : undefined}
        >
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
      </BackgroundScope.Provider>
      {hasTrack && (
        <MobileNowPlaying
          open={expanded}
          onClose={() => setExpanded(false)}
          onOpenQueue={openQueue}
          pullDistance={pullDistanceRef.current}
          pullState={pullState}
          pullRootRef={pullRootRef}
        />
      )}
    </>
  );
});
