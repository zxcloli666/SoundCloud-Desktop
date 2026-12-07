import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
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
    a.rightPanelOpen === b.rightPanelOpen &&
    a.splitRatio === b.splitRatio &&
    a.urn === b.urn &&
    a.lyricsKey === b.lyricsKey &&
    a.isLocal === b.isLocal
  );
}

const LyricsPanelBody = memo(function LyricsPanelBody({ panel }: { panel: LyricsPanelView }) {
  const gates = usePerfGates();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const splitLayoutRef = useRef<HTMLDivElement | null>(null);
  const coverRaw = useSlice('ui.player_track', (t) => t?.coverRaw ?? null);
  const hasVideo = useSlice('ui.player_track', (t) => t?.hasVideo ?? false);
  const visualizerEnabled = useSlice('settings.core', (s) => s?.lyricsVisualizer ?? false);
  const videoBehind = useSlice('settings.core', (s) => s?.videoPlace === 'background');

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

  const splitPercent = panel.splitRatio * 100;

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
        isLocal={panel.isLocal}
        hasVideo={hasVideo}
        tab={panel.tab}
        rightPanelOpen={panel.rightPanelOpen}
        onSelectTab={onSelectTab}
        onTogglePanel={onTogglePanel}
        onClose={onClose}
      />

      {panel.rightPanelOpen ? (
        <div
          ref={splitLayoutRef}
          className="ly-panel__split"
          style={{ gridTemplateColumns: `${splitPercent}% ${100 - splitPercent}%` }}
        >
          <div className="ly-panel__cell">
            <TrackColumn />
          </div>

          <SplitDivider
            splitRatio={panel.splitRatio}
            onChange={onSplitChange}
            layoutRef={splitLayoutRef}
          />

          <div className="ly-panel__pane">
            {panel.tab === 'comments' ? (
              <TimedCommentsRail urn={urn} onSeek={onSeek} variant="panel" />
            ) : (
              <LyricsPane urn={urn} lyricsKey={panel.lyricsKey} isLocal={panel.isLocal} />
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
  if (!panel?.open || !panel.urn) return null;
  return <LyricsPanelBody panel={panel} />;
});
