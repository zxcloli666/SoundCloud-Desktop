import { memo, useEffect, useMemo } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import type { HomeBlock } from '../core/gen/rpc';
import { DesktopHomePage } from './DesktopHomePage';
import type { HomeGroup } from './HomeFrame';
import { MobileHomePage } from './MobileHomePage';
import './HomePage.css';

const DEFAULT_BLOCKS: HomeBlock[] = ['river', 'activity', 'shelf'];

function groupBlocks(blocks: ReadonlyArray<HomeBlock>): HomeGroup[] {
  const groups: HomeGroup[] = [];
  for (const id of blocks) {
    if (
      id === 'river' ||
      id === 'activity' ||
      id === 'moments' ||
      id === 'shelf' ||
      id === 'releases'
    ) {
      groups.push({ kind: id });
      continue;
    }
    const last = groups[groups.length - 1];
    if (last?.kind === 'archive') last.shelves.push(id);
    else groups.push({ kind: 'archive', shelves: [id] });
  }
  return groups;
}

export const HomePage = memo(function HomePage() {
  const mobile = useMobileUi();
  const blocks = useSlice('ui.home_layout', (l) => l?.blocks ?? DEFAULT_BLOCKS);
  const groups = useMemo(() => groupBlocks(blocks), [blocks]);

  useEffect(() => {
    void rpc('ui.home_mount', { mounted: true }).catch(() => {});
    return () => {
      void rpc('ui.home_mount', { mounted: false }).catch(() => {});
    };
  }, []);

  const View = mobile ? MobileHomePage : DesktopHomePage;
  return <View groups={groups} />;
});
