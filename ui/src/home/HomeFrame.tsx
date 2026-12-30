import { memo, type ReactNode } from 'react';
import { ProfileScope } from '../core/profile';
import { openLayoutContextMenu } from '../player/LayoutContextMenu';
import { ActivityShelf } from './ActivityShelf';
import { type ArchiveKind, ArchiveStation } from './ArchiveStation';
import { FlowDeck } from './FlowDeck';
import { HomeShelf } from './HomeShelf';
import { MomentsShelf } from './MomentsShelf';
import { ReleasesShelf } from './ReleasesShelf';

export type HomeGroup =
  | { kind: 'river' }
  | { kind: 'activity' }
  | { kind: 'moments' }
  | { kind: 'shelf' }
  | { kind: 'releases' }
  | { kind: 'archive'; shelves: ArchiveKind[] };

function openHomeMenu(event: React.MouseEvent) {
  if (!event.defaultPrevented) openLayoutContextMenu('home', event);
}

export const HomeFrame = memo(function HomeFrame({ children }: { children: ReactNode }) {
  return (
    <ProfileScope id="home-page">
      <div data-ui="page" data-page="home" className="hm-page" onContextMenu={openHomeMenu}>
        <div className="hm-inner">{children}</div>
      </div>
    </ProfileScope>
  );
});

export const HomeBlocks = memo(function HomeBlocks({ groups }: { groups: HomeGroup[] }) {
  const firstArchive = groups.findIndex((g) => g.kind === 'archive');

  return (
    <>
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
    </>
  );
});
