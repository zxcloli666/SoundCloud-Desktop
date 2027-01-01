import { memo, type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { LyricsPanelTab, LyricsPanelView } from '../core/gen/rpc';
import { usePerfGates, VideoSlot } from '../ui';
import { LyricsBackdrop } from './LyricsBackdrop';
import { LyricsHeader } from './LyricsHeader';
import { LyricsVisualizer } from './LyricsVisualizer';
import { QuoteCardModal } from './QuoteCardModal';

export const LyricsPanelFrame = memo(function LyricsPanelFrame({
  panel,
  children,
}: {
  panel: LyricsPanelView;
  children: ReactNode;
}) {
  const gates = usePerfGates();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const coverRaw = useSlice('ui.player_track', (t) => t?.cover_raw ?? null);
  const hasVideo = useSlice('ui.player_track', (t) => t?.has_video ?? false);
  const visualizerEnabled = useSlice('settings.core', (s) => s?.lyrics_visualizer ?? false);
  const videoBehind = useSlice('settings.core', (s) => s?.video_place === 'background');
  const [quoteOpen, setQuoteOpen] = useState(false);

  const markSettled = useCallback(() => {
    const el = rootRef.current;
    if (!el) return;
    el.dataset.settled = '';
    document.documentElement.dataset.lyricsSettled = '1';
  }, []);

  useEffect(() => {
    if (!(gates.light || gates.reduced)) return;
    markSettled();
  }, [gates.light, gates.reduced, markSettled]);

  useEffect(
    () => () => {
      delete document.documentElement.dataset.lyricsSettled;
    },
    [],
  );

  const onSelectTab = useCallback((tab: LyricsPanelTab) => {
    void rpc('ui.lyrics_set_tab', { tab }).catch(() => {});
  }, []);

  const onTogglePanel = useCallback(() => {
    void rpc('ui.lyrics_toggle_right').catch(() => {});
  }, []);

  const onClose = useCallback(() => {
    void rpc('ui.set_lyrics_open', { open: false }).catch(() => {});
  }, []);

  const urn = panel.urn;
  if (!urn) return null;

  return (
    <div
      ref={rootRef}
      data-ui="lyrics"
      data-scheme="dark"
      className="ly-panel"
      onAnimationEnd={(e) => {
        if (e.target === e.currentTarget) markSettled();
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
        visualizerEnabled={visualizerEnabled}
        onOpenQuote={() => setQuoteOpen(true)}
        onSelectTab={onSelectTab}
        onTogglePanel={onTogglePanel}
        onClose={onClose}
      />
      <QuoteCardModal
        open={quoteOpen}
        lyricsKey={panel.lyrics_key}
        onClose={() => setQuoteOpen(false)}
      />

      {children}
    </div>
  );
});
