import { memo, useEffect, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type { HomeBlock } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { openLayoutContextMenu } from '../player/LayoutContextMenu';
import { StudioCard, useArtistStudio } from '../studio';
import { ActivityShelf } from './ActivityShelf';
import { type ArchiveKind, ArchiveStation } from './ArchiveStation';
import { FlowDeck } from './FlowDeck';
import { HomeShelf } from './HomeShelf';
import { MomentsShelf } from './MomentsShelf';
import { ReleasesShelf } from './ReleasesShelf';
import './HomePage.css';

const DEFAULT_BLOCKS: HomeBlock[] = ['river', 'activity', 'shelf'];

type HomeGroup =
  | { kind: 'river' }
  | { kind: 'activity' }
  | { kind: 'moments' }
  | { kind: 'shelf' }
  | { kind: 'releases' }
  | { kind: 'archive'; shelves: ArchiveKind[] };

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

function openHomeMenu(event: React.MouseEvent) {
  if (!event.defaultPrevented) openLayoutContextMenu('home', event);
}

const HomeStudioBanner = memo(function HomeStudioBanner() {
  const t = useT();
  const { isArtist, homeDismissed, dismissHome, openStudio } = useArtistStudio();
  if (!isArtist || homeDismissed) return null;
  return (
    <StudioCard
      variant="home"
      onOpen={openStudio}
      onDismiss={dismissHome}
      labels={{
        badge: t('studioBadge'),
        title: t('studioCardTitle'),
        subtitle: t('studioCardSubHome'),
        chips: [
          t('studioChipXray'),
          t('studioChipSoundMap'),
          t('studioChipGeo'),
          t('studioChipPromo'),
        ],
        cta: t('studioOpenCta'),
        dismissAria: t('studioDismiss'),
      }}
    />
  );
});

export const HomePage = memo(function HomePage() {
  const blocks = useSlice('ui.home_layout', (l) => l?.blocks ?? DEFAULT_BLOCKS);
  const groups = useMemo(() => groupBlocks(blocks), [blocks]);

  useEffect(() => {
    void rpc('ui.home_mount', { mounted: true }).catch(() => {});
    return () => {
      void rpc('ui.home_mount', { mounted: false }).catch(() => {});
    };
  }, []);

  const firstArchive = groups.findIndex((g) => g.kind === 'archive');

  return (
    <ProfileScope id="home-page">
      <div data-ui="page" data-page="home" className="hm-page" onContextMenu={openHomeMenu}>
        <div className="hm-inner">
          <ProfileScope id="home-studio-banner">
            <HomeStudioBanner />
          </ProfileScope>
          {groups.map((group, idx) => {
            if (group.kind === 'river') return <FlowDeck key="river" />;
            if (group.kind === 'activity') {
              return (
                <ProfileScope key="activity" id="home-activity">
                  <ActivityShelf />
                </ProfileScope>
              );
            }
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
      </div>
    </ProfileScope>
  );
});
