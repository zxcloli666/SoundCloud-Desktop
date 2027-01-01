import { type MouseEvent, memo, type PointerEvent as ReactPointerEvent } from 'react';
import type { CollectionTrackItem, LibraryOrderSection, TrackMenuSurface } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import type { SelectionKey } from '../selection';
import {
  ClockIcon,
  DiscIcon,
  HeadphonesIcon,
  HeartIcon,
  ListPlusIcon,
  PlaylistAddIcon,
} from './Icons';
import { ColumnHandle } from './TrackColumns';
import './CollectionTrackList.css';

export type TrackRowItem = Pick<
  CollectionTrackItem,
  | 'urn'
  | 'title'
  | 'artist'
  | 'artist_urn'
  | 'artist_route'
  | 'album_id'
  | 'cover_raw'
  | 'duration_ms'
  | 'plays'
  | 'likes'
  | 'rating'
  | 'has_video'
> & {
  genre_color?: string | null;
  release_year?: number | null;
  release_date?: string | null;
};

export type CollectionTrackRowProps = {
  item: TrackRowItem;
  index: number;
  selectionKey?: SelectionKey | null;
  playlistUrn?: string | null;
  menuSurface?: TrackMenuSurface;
  reorderable?: boolean;
  reserveGrip?: boolean;
  dragging?: boolean;
  showGenreBar?: boolean;
  showAddToPlaylist?: boolean;
  showReleaseDate?: boolean;
  orderSection?: LibraryOrderSection | null;
  fixedLiked?: boolean;
  fixedSuperliked?: boolean;
  onPlay: (index: number) => void;
  onHover?: (urn: string | null) => void;
  onRemove?: (urn: string) => void;
  onPointerDownRow?: (index: number, event: ReactPointerEvent<HTMLElement>) => void;
};

export function sameCollectionTrack(a: TrackRowItem, b: TrackRowItem): boolean {
  return (
    a === b ||
    (a.urn === b.urn &&
      a.title === b.title &&
      a.artist === b.artist &&
      a.artist_urn === b.artist_urn &&
      a.artist_route === b.artist_route &&
      a.album_id === b.album_id &&
      a.cover_raw === b.cover_raw &&
      a.duration_ms === b.duration_ms &&
      a.plays === b.plays &&
      a.likes === b.likes &&
      a.genre_color === b.genre_color &&
      a.release_year === b.release_year &&
      a.release_date === b.release_date &&
      a.rating?.tier === b.rating?.tier &&
      a.rating?.quality === b.rating?.quality &&
      a.has_video === b.has_video)
  );
}

export const TrackRowColumns = memo(function TrackRowColumns({
  wideActs,
  removable,
  reserveGrip = false,
}: {
  wideActs: boolean;
  removable: boolean;
  reserveGrip?: boolean;
}) {
  return (
    <div data-ui="track-columns" className="ui-clist__cols">
      {reserveGrip && <span className="ui-clist__col-grip" />}
      <span className="ui-clist__cols-grow" />
      <span className="ui-clist__col-rate" />
      <span className="ui-col-cell ui-clist__col-plays">
        <ColumnHandle id="plays" />
        <HeadphonesIcon size={12} />
      </span>
      <span className="ui-col-cell ui-clist__col-likes">
        <ColumnHandle id="likes" />
        <HeartIcon size={12} />
      </span>
      <span className={wideActs ? 'ui-clist__col-acts is-wide' : 'ui-clist__col-acts'} />
      <span className="ui-clist__col-dur">
        <ClockIcon size={12} />
      </span>
      {removable && <span className="ui-clist__col-rm" />}
    </div>
  );
});

export const CollectionTrackActions = memo(function CollectionTrackActions({
  urn,
  albumId,
  showAddToPlaylist,
  fixedLiked,
  fixedSuperliked,
  onAddPlaylist,
  onOpenAlbum,
  onPlayNext,
}: {
  urn: string;
  albumId: string | null;
  showAddToPlaylist: boolean;
  fixedLiked?: boolean;
  fixedSuperliked?: boolean;
  onAddPlaylist: (e?: MouseEvent) => void;
  onOpenAlbum: (e?: MouseEvent) => void;
  onPlayNext: (e?: MouseEvent) => void;
}) {
  const t = useT();
  return (
    <div className={showAddToPlaylist ? 'ui-crow__acts is-wide' : 'ui-crow__acts'}>
      <ProfileScope id="row-like">
        <RowLikeLeaf urn={urn} fixedLiked={fixedLiked} fixedSuperliked={fixedSuperliked} />
      </ProfileScope>
      {showAddToPlaylist && (
        <button
          type="button"
          onClick={onAddPlaylist}
          title={t('addToPlaylist')}
          aria-label={t('addToPlaylist')}
          className="ui-crow__act"
        >
          <PlaylistAddIcon size={14} />
        </button>
      )}
      {albumId && (
        <button
          type="button"
          onClick={onOpenAlbum}
          title={t('libOpenAlbum')}
          aria-label={t('libOpenAlbum')}
          className="ui-crow__act"
        >
          <DiscIcon size={14} />
        </button>
      )}
      <button
        type="button"
        onClick={onPlayNext}
        title={t('libPlayNext')}
        aria-label={t('libPlayNext')}
        className="ui-crow__act"
      >
        <ListPlusIcon size={14} />
      </button>
    </div>
  );
});
