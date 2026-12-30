import { memo } from 'react';
import type { LyricsPanelView } from '../core/gen/rpc';
import { LyricsPanelPane } from './LyricsPanelPane';

export const MobileLyricsPanel = memo(function MobileLyricsPanel({
  panel,
}: {
  panel: LyricsPanelView;
}) {
  return (
    <div className="ly-panel__mobile">
      <LyricsPanelPane panel={panel} />
    </div>
  );
});
