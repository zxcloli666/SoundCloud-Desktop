import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useBackHandler, useMobileUi, useSlice } from '../core';
import type { LyricsPanelTab, LyricsPanelView } from '../core/gen/rpc';
import { usePerfGates, VideoSlot } from '../ui';
import { LyricsBackdrop } from './LyricsBackdrop';
import { LyricsHeader } from './LyricsHeader';
import { LyricsPane } from './LyricsPane';
import { LyricsVisualizer } from './LyricsVisualizer';
import { SplitDivider } from './SplitDivider';
import { TimedCommentsRail } from './TimedCommentsRail';
import { TrackColumn } from './TrackColumn';
import './LyricsPanel.css';

function samePanel(a: LyricsPanelView | undefined, b: LyricsPanelView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.open === b.open &&
    a.tab === b.tab &&
    a.right_panel_open === b.right_panel_open &&
    a.split_ratio === b.split_ratio &&
    a.urn === b.urn &&
    a.lyrics_key === b.lyrics_key &&
    a.is_local === b.is_local
  );
}

const LyricsPanelBody = memo(function LyricsPanelBody({ panel }: { panel: LyricsPanelView }) {
  const gates = usePerfGates();
  const mobile = useMobileUi();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const splitLayoutRef = useRef<HTMLDivElement | null>(null);
  const coverRaw = useSlice('ui.player_track', (t) => t?.cover_raw ?? null);
  const hasVideo = useSlice('ui.player_track', (t) => t?.has_video ?? false);
  const visualizerEnabled = useSlice('settings.core', (s) => s?.lyrics_visualizer ?? false);
  const videoBehind = useSlice('settings.core', (s) => s?.video_place === 'background');

  useEffect(() => {
    const el = rootRef.current;
    if (!el) return;
    if (gates.light || gates.reduced) {
      el.dataset.settled = '';
    }
  }, [gates.light, gates.reduced]);

  const onSelectTab = useCallback((tab: LyricsPanelTab) => {
    void rpc('ui.lyrics_set_tab', { tab }).catch(() => {});
  }, []);

  const onTogglePanel = useCallback(() => {
    void rpc('ui.lyrics_toggle_right').catch(() => {});
  }, []);

  const onClose = useCallback(() => {
    void rpc('ui.set_lyrics_open', { open: false }).catch(() => {});
  }, []);

  const onSplitChange = useCallback((ratio: number) => {
    void rpc('ui.lyrics_set_split', { ratio }).catch(() => {});
  }, []);

  const onSeek = useCallback((seconds: number) => {
    void rpc('player.seek', { pos: Math.max(0, seconds) }).catch(() => {});
  }, []);

  const urn = panel.urn;
  if (!urn) return null;

  const splitPercent = panel.split_ratio * 100;

  return (
    <div
      ref={rootRef}
      data-ui="lyrics"
      data-scheme="dark"
      className="ly-panel"
      onAnimationEnd={(e) => {
        if (e.target === e.currentTarget) e.currentTarget.dataset.settled = '';
      }}
    >
      <LyricsBackdrop coverRaw={coverRaw} />
      <VideoSlot host="player-background" active={videoBehind} />
      {visualizerEnabled && <LyricsVisualizer />}

      <LyricsHeader
        urn={urn}
        isLocal={panel.is_local}
        hasVideo={hasVideo}
        tab={panel.tab}
        rightPanelOpen={panel.right_panel_open}
        onSelectTab={onSelectTab}
        onTogglePanel={onTogglePanel}
        onClose={onClose}
      />

      {mobile ? (
        <div className="ly-panel__mobile">
          <div className="ly-panel__pane">
            {panel.tab === 'comments' ? (
              <TimedCommentsRail urn={urn} onSeek={onSeek} variant="panel" />
            ) : (
              <LyricsPane urn={urn} lyricsKey={panel.lyrics_key} isLocal={panel.is_local} />
            )}
          </div>
        </div>
      ) : panel.right_panel_open ? (
        <div
          ref={splitLayoutRef}
          className="ly-panel__split"
          style={{ gridTemplateColumns: `${splitPercent}% ${100 - splitPercent}%` }}
        >
          <div className="ly-panel__cell">
            <TrackColumn />
          </div>

          <SplitDivider
            splitRatio={panel.split_ratio}
            onChange={onSplitChange}
            layoutRef={splitLayoutRef}
          />

          <div className="ly-panel__pane">
            {panel.tab === 'comments' ? (
              <TimedCommentsRail urn={urn} onSeek={onSeek} variant="panel" />
            ) : (
              <LyricsPane urn={urn} lyricsKey={panel.lyrics_key} isLocal={panel.is_local} />
            )}
          </div>
        </div>
      ) : (
        <div className="ly-panel__focus">
          <TrackColumn focus />
        </div>
      )}
    </div>
  );
});

export const LyricsPanel = memo(function LyricsPanel() {
  const panel = useSlice('ui.lyrics_panel', (v) => v, samePanel);
  const open = Boolean(panel?.open && panel.urn);
  useBackHandler(open, () => {
    void rpc('ui.set_lyrics_open', { open: false }).catch(() => {});
  });
  if (!open || !panel) return null;
  return <LyricsPanelBody panel={panel} />;
});
