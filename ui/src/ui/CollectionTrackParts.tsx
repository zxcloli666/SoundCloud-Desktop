import { type MouseEvent, memo } from 'react';
import type { CollectionTrackItem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import type { SelectionKey } from '../selection';
import { DiscIcon, ListPlusIcon, PlaylistAddIcon } from './Icons';

export type CollectionTrackRowProps = {
  item: CollectionTrackItem;
  index: number;
  selectionKey?: SelectionKey | null;
  playlistUrn?: string | null;
  reorderable?: boolean;
  showGenreBar?: boolean;
  showAddToPlaylist?: boolean;
  onPlay: (index: number) => void;
  onHover?: (urn: string | null) => void;
  onRemove?: (urn: string) => void;
  onDragStartIndex?: (index: number) => void;
  onDropAtIndex?: (targetIndex: number) => void;
};

export function sameCollectionTrack(a: CollectionTrackItem, b: CollectionTrackItem): boolean {
  return (
    a === b ||
    (a.key === b.key &&
      a.urn === b.urn &&
      a.title === b.title &&
      a.artist === b.artist &&
      a.coverRaw === b.coverRaw &&
      a.durationMs === b.durationMs &&
      a.plays === b.plays &&
      a.likes === b.likes &&
      a.genreColor === b.genreColor &&
      a.locked === b.locked &&
      a.hasVideo === b.hasVideo)
  );
}

export const CollectionTrackActions = memo(function CollectionTrackActions({
  urn,
  albumId,
  showAddToPlaylist,
  onAddPlaylist,
  onOpenAlbum,
  onPlayNext,
}: {
  urn: string;
  albumId: string | null;
  showAddToPlaylist: boolean;
  onAddPlaylist: (e?: MouseEvent) => void;
  onOpenAlbum: (e?: MouseEvent) => void;
  onPlayNext: (e?: MouseEvent) => void;
}) {
  const t = useT();
  return (
    <div className="ui-crow__acts">
      <ProfileScope id="row-like">
        <RowLikeLeaf urn={urn} />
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
