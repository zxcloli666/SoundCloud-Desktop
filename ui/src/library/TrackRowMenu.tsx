import { memo } from 'react';
import { rpc } from '../core';
import type { LibraryOrderSection, LibraryTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  DislikeIcon,
  ListPlusIcon,
  Menu,
  MenuItem,
  MenuSeparator,
  PlaylistAddIcon,
  StarIcon,
} from '../ui';

export const TrackRowMenu = memo(function TrackRowMenu({
  item,
  point,
  orderSection,
  orderable,
  onPlayNext,
  onAddPlaylist,
  onClose,
}: {
  item: LibraryTrackItem;
  point: { x: number; y: number };
  orderSection?: LibraryOrderSection;
  orderable: boolean;
  onPlayNext: () => void;
  onAddPlaylist: () => void;
  onClose: () => void;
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
      <MenuItem
        icon={<StarIcon size={14} filled={item.superliked} />}
        label={t('superlike')}
        onClick={() => {
          void rpc('library.superlike', { urn: item.urn, on: !item.superliked }).catch(() => {});
          onClose();
        }}
      />
      {orderable && orderSection && (
        <>
          <MenuSeparator />
          <MenuItem
            label={t('libMoveTop')}
            onClick={() => {
              void rpc('ui.library_reorder', {
                section: orderSection,
                urn: item.urn,
                target: { to: 'top' },
              }).catch(() => {});
              onClose();
            }}
          />
          <MenuItem
            label={t('libMoveBottom')}
            onClick={() => {
              void rpc('ui.library_reorder', {
                section: orderSection,
                urn: item.urn,
                target: { to: 'bottom' },
              }).catch(() => {});
              onClose();
            }}
          />
        </>
      )}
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
