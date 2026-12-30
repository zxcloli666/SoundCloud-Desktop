import { memo } from 'react';
import { rpc, useBackHandler, useMobileUi, useSlice } from '../core';
import type { LyricsPanelView } from '../core/gen/rpc';
import { DesktopLyricsPanel } from './DesktopLyricsPanel';
import { LyricsPanelFrame } from './LyricsPanelFrame';
import { MobileLyricsPanel } from './MobileLyricsPanel';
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

const LyricsPanelContent = memo(function LyricsPanelContent({ panel }: { panel: LyricsPanelView }) {
  const mobile = useMobileUi();
  return (
    <LyricsPanelFrame panel={panel}>
      {mobile ? <MobileLyricsPanel panel={panel} /> : <DesktopLyricsPanel panel={panel} />}
    </LyricsPanelFrame>
  );
});

export const LyricsPanel = memo(function LyricsPanel() {
  const panel = useSlice('ui.lyrics_panel', (v) => v, samePanel);
  const open = Boolean(panel?.open && panel.urn);
  useBackHandler(open, () => {
    void rpc('ui.set_lyrics_open', { open: false }).catch(() => {});
  });
  if (!open || !panel) return null;
  return <LyricsPanelContent panel={panel} />;
});
