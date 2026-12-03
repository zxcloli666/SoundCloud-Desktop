import { memo, useCallback, useEffect, useMemo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { HomeBlock, HomeBlockEntry } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { CheckIcon, Menu, MenuItem, MenuSeparator } from '../ui';
import { type ArchiveKind, ArchiveStation } from './ArchiveStation';
import { FlowDeck } from './FlowDeck';
import { HomeShelf } from './HomeShelf';
import { MomentsShelf } from './MomentsShelf';
import { ReleasesShelf } from './ReleasesShelf';
import './HomePage.css';

const DEFAULT_BLOCKS: HomeBlock[] = ['river', 'shelf'];
const EMPTY_ALL_BLOCKS: HomeBlockEntry[] = [];

type HomeGroup =
  | { kind: 'river' }
  | { kind: 'moments' }
  | { kind: 'shelf' }
  | { kind: 'releases' }
  | { kind: 'archive'; shelves: ArchiveKind[] };

const BLOCK_LABELS: Record<HomeBlock, MessageKey> = {
  river: 'homeBlockRiver',
  moments: 'homeMomentsTitle',
  shelf: 'homeBlockShelf',
  releases: 'homeReleasesTitle',
  superlikes: 'homeTabSuperliked',
  likes: 'homeTabLiked',
  recommended: 'homeRecommended',
};

function groupBlocks(blocks: ReadonlyArray<HomeBlock>): HomeGroup[] {
  const groups: HomeGroup[] = [];
  for (const id of blocks) {
    if (id === 'river' || id === 'moments' || id === 'shelf' || id === 'releases') {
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
  const t = useT();
  const blocks = useSlice('ui.home_layout', (l) => l?.blocks ?? DEFAULT_BLOCKS);
  const allBlocks = useSlice('ui.home_layout', (l) => l?.allBlocks ?? EMPTY_ALL_BLOCKS);
  const groups = useMemo(() => groupBlocks(blocks), [blocks]);
  const [menuAt, setMenuAt] = useState<{ x: number; y: number } | null>(null);

  useEffect(() => {
    void rpc('ui.home_mount', { mounted: true }).catch(() => {});
    return () => {
      void rpc('ui.home_mount', { mounted: false }).catch(() => {});
    };
  }, []);

  const onContextMenu = useCallback((event: React.MouseEvent) => {
    if (event.defaultPrevented) return;
    event.preventDefault();
    setMenuAt({ x: event.clientX, y: event.clientY });
  }, []);

  const closeMenu = useCallback(() => setMenuAt(null), []);
  const firstArchive = groups.findIndex((g) => g.kind === 'archive');

  return (
    <ProfileScope id="home-page">
      <div data-ui="page" data-page="home" className="hm-page" onContextMenu={onContextMenu}>
        <div className="hm-inner">
          {groups.map((group, idx) => {
            if (group.kind === 'river') return <FlowDeck key="river" />;
            if (group.kind === 'moments') {
              return (
                <ProfileScope key="moments" id="home-moments">
                  <MomentsShelf />
                </ProfileScope>
              );
            }
            if (group.kind === 'shelf') {
              return (
                <ProfileScope key="shelf" id="home-shelf">
                  <HomeShelf />
                </ProfileScope>
              );
            }
            if (group.kind === 'releases') {
              return (
                <ProfileScope key="releases" id="home-releases">
                  <ReleasesShelf />
                </ProfileScope>
              );
            }
            return (
              <ProfileScope key={group.shelves.join(',')} id="home-archive">
                <ArchiveStation shelves={group.shelves} titled={idx === firstArchive} />
              </ProfileScope>
            );
          })}
        </div>

        <Menu
          open={menuAt !== null}
          point={menuAt}
          ariaLabel={t('homeLayoutBlocks')}
          onClose={closeMenu}
        >
          {allBlocks.map((entry) => (
            <MenuItem
              key={entry.id}
              label={t(BLOCK_LABELS[entry.id])}
              active={!entry.hidden}
              right={!entry.hidden ? <CheckIcon size={13} /> : undefined}
              onClick={() => void rpc('ui.home_toggle_block', { id: entry.id }).catch(() => {})}
            />
          ))}
          <MenuSeparator />
          <MenuItem
            label={t('homeLayoutReset')}
            onClick={() => {
              void rpc('ui.home_reset_blocks').catch(() => {});
              closeMenu();
            }}
          />
        </Menu>
      </div>
    </ProfileScope>
  );
});
