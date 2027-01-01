import { memo, useRef } from 'react';
import { ProfileScope } from '../core/profile';
import { sidebarWidth, useSidebarCollapsed } from '../shell/SidebarChrome';
import { useLayoutContextMenu } from './LayoutContextMenu';
import { NowPlayingGlow } from './NowPlayingGlow';
import { DockLoadRing } from './PlayerLoad';
import { PlayerSeek } from './PlayerSeek';
import { PlayerTrack } from './PlayerTrack';
import { PlayerTransportRow, PlayerZone, PlayerZoneBoard } from './PlayerZones';
import { usePlayerDockHeight, usePlayerDockStatus } from './usePlayerDock';

export const DesktopNowPlayingBar = memo(function DesktopNowPlayingBar() {
  const collapsed = useSidebarCollapsed();
  const dockRef = useRef<HTMLDivElement | null>(null);
  const layoutMenu = useLayoutContextMenu('player');
  usePlayerDockStatus(dockRef);
  usePlayerDockHeight(dockRef, 24);

  return (
    <div
      className="npb"
      data-ui="player"
      style={{ left: sidebarWidth(collapsed), right: 'var(--right-dock)' }}
    >
      <NowPlayingGlow />

      <div
        ref={dockRef}
        className="npb-dock"
        data-playing="false"
        onContextMenu={(e) => {
          if ((e.target as HTMLElement).closest('.npb-meta')) return;
          layoutMenu.onContextMenu(e);
        }}
      >
        <div className="npb-glass" />
        <DockLoadRing />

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
      </div>
      {layoutMenu.menu}
    </div>
  );
});
