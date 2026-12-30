import { memo, type PointerEvent as ReactPointerEvent, useCallback } from 'react';
import { rpc } from '../core';
import type { LibraryOrderSection, LibraryPlaySource, LibraryTrackItem } from '../core/gen/rpc';
import type { SelectionKey } from '../selection';
import { CollectionTrackRow } from '../ui';

export const LibraryTrackRow = memo(function LibraryTrackRow({
  item,
  index,
  source,
  selectionKey,
  orderSection,
  orderable = false,
  dragging = false,
  fixedLiked,
  fixedSuperliked,
  onPointerDownRow,
}: {
  item: LibraryTrackItem;
  index: number;
  source: LibraryPlaySource;
  selectionKey?: SelectionKey | null;
  orderSection?: LibraryOrderSection;
  orderable?: boolean;
  dragging?: boolean;
  fixedLiked?: boolean;
  fixedSuperliked?: boolean;
  onPointerDownRow?: (index: number, event: ReactPointerEvent<HTMLElement>) => void;
}) {
  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', { source, urn: item.urn }).catch(() => {});
  }, [source, item.urn]);

  return (
    <CollectionTrackRow
      item={item}
      index={index}
      selectionKey={selectionKey}
      menuSurface="library"
      orderSection={orderable ? orderSection : undefined}
      reorderable={orderable}
      reserveGrip
      dragging={dragging}
      showAddToPlaylist
      fixedLiked={fixedLiked}
      fixedSuperliked={fixedSuperliked}
      onPlay={onPlay}
      onPointerDownRow={onPointerDownRow}
    />
  );
});
