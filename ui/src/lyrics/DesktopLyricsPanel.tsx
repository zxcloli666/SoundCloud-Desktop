import { memo, useCallback, useRef } from 'react';
import { rpc } from '../core';
import type { LyricsPanelView } from '../core/gen/rpc';
import { LyricsPanelPane } from './LyricsPanelPane';
import { SplitDivider } from './SplitDivider';
import { TrackColumn } from './TrackColumn';

export const DesktopLyricsPanel = memo(function DesktopLyricsPanel({
  panel,
}: {
  panel: LyricsPanelView;
}) {
  const splitLayoutRef = useRef<HTMLDivElement | null>(null);
  const onSplitChange = useCallback((ratio: number) => {
    void rpc('ui.lyrics_set_split', { ratio }).catch(() => {});
  }, []);

  if (!panel.urn) return null;
  if (!panel.right_panel_open) {
    return (
      <div className="ly-panel__focus">
        <TrackColumn focus />
      </div>
    );
  }

  const splitPercent = panel.split_ratio * 100;
  return (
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

      <LyricsPanelPane panel={panel} />
    </div>
  );
});
