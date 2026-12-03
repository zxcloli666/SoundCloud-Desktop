import { type MouseEvent, memo } from 'react';
import { rpc } from '../core';
import type { CollectionTrackItem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import { navigate } from '../router';
import { DiscIcon, DislikeIcon, ListPlusIcon, PlaylistAddIcon, TrashIcon } from './Icons';
import { Menu, MenuItem, MenuSeparator } from './Menu';

export type CollectionTrackRowProps = {
  item: CollectionTrackItem;
  index: number;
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

export const CollectionTrackMenu = memo(function CollectionTrackMenu({
  item,
  point,
  onClose,
  onPlayNext,
  onAddPlaylist,
  onRemove,
}: {
  item: CollectionTrackItem;
  point: { x: number; y: number };
  onClose: () => void;
  onPlayNext: () => void;
  onAddPlaylist: () => void;
  onRemove?: (urn: string) => void;
}) {
  const t = useT();
  return (
    <Menu open point={point} ariaLabel={item.title} onClose={onClose}>
      <MenuItem
        icon={<ListPlusIcon size={14} />}
        label={t('libPlayNext')}
        onClick={() => {
          onPlayNext();
          onClose();
        }}
      />
      <MenuItem
        icon={<PlaylistAddIcon size={14} />}
        label={t('addToPlaylist')}
        onClick={() => {
          onAddPlaylist();
          onClose();
        }}
      />
      <MenuSeparator />
      <MenuItem
        label={t('libOpenTrack')}
        onClick={() => {
          navigate(`/track/${encodeURIComponent(item.urn)}`);
          onClose();
        }}
      />
      {item.artistUrn && (
        <MenuItem
          label={t('libOpenArtist')}
          onClick={() => {
            if (item.artistUrn) navigate(`/user/${encodeURIComponent(item.artistUrn)}`);
            onClose();
          }}
        />
      )}
      {item.albumId && (
        <MenuItem
          label={t('libOpenAlbum')}
          onClick={() => {
            if (item.albumId) navigate(`/album/${encodeURIComponent(item.albumId)}`);
            onClose();
          }}
        />
      )}
      {onRemove && (
        <>
          <MenuSeparator />
          <MenuItem
            icon={<TrashIcon size={14} />}
            label={t('plRemoveTrack')}
            danger
            onClick={() => {
              onRemove(item.urn);
              onClose();
            }}
          />
        </>
      )}
      <MenuSeparator />
      <MenuItem
        icon={<DislikeIcon size={14} />}
        label={t('dislike')}
        danger
        onClick={() => {
          void rpc('library.dislike', { urn: item.urn }).catch(() => {});
          onClose();
        }}
      />
    </Menu>
  );
});
