import { memo, useCallback } from 'react';
import { rpc } from '../core';
import type { LyricsPanelView } from '../core/gen/rpc';
import { LyricsPane } from './LyricsPane';
import { TimedCommentsRail } from './TimedCommentsRail';

export const LyricsPanelPane = memo(function LyricsPanelPane({
  panel,
}: {
  panel: LyricsPanelView;
}) {
  const onSeek = useCallback((seconds: number) => {
    void rpc('player.seek', { pos: Math.max(0, seconds) }).catch(() => {});
  }, []);
  const urn = panel.urn;
  if (!urn) return null;

  return (
    <div className="ly-panel__pane">
      {panel.tab === 'comments' ? (
        <TimedCommentsRail urn={urn} onSeek={onSeek} variant="panel" />
      ) : (
        <LyricsPane urn={urn} lyricsKey={panel.lyrics_key} isLocal={panel.is_local} />
      )}
    </div>
  );
});
