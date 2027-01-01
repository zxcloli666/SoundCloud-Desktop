import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryHubBlock } from '../core/gen/rpc';
import { LibraryHubBody } from '../library/LibraryHubBody';
import { SoundprintBars } from '../library/SoundPrintMasthead';
import './MobileHomeLibrary.css';

// Library hub blocks that Home does not already show via its shelves and stations.
export const MOBILE_HOME_LIBRARY_BLOCKS: ReadonlyArray<LibraryHubBlock> = [
  'stats',
  'playlists',
  'local',
  'dislikes',
];

export const MobileHomeLibrary = memo(function MobileHomeLibrary() {
  const authenticated = useSlice('ui.home_layout', (l) => l?.authenticated ?? false);
  const sound = useSlice('ui.library_hub', (h) => h?.soundprint);
  const genre = useSlice('ui.library_hub', (h) => h?.genre ?? null);

  useEffect(() => {
    if (!authenticated) return;
    void rpc('ui.library_mount', { mode: 'hub' }).catch(() => {});
    return () => {
      void rpc('ui.library_mount', { mode: 'none' }).catch(() => {});
    };
  }, [authenticated]);

  if (!authenticated) return null;

  return (
    <div data-ui="mobile-home-library" className="mhl">
      {sound?.has_data && (
        <section data-ui="mobile-home-soundprint" className="mhl-card">
          <SoundprintBars spectrum={sound.spectrum} selected={genre} />
        </section>
      )}
      <LibraryHubBody only={MOBILE_HOME_LIBRARY_BLOCKS} hideEmpty />
    </div>
  );
});
