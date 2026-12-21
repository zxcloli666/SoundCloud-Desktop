import { memo, useCallback, useState } from 'react';
import { rpc } from '../../core';
import type { ChatGalleryItem } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { VirtualGrid } from '../../ui';
import { MediaFace } from './MediaFace';

const GalleryTile = memo(function GalleryTile({
  convId,
  item,
  index,
  focused,
  onFocusIndex,
}: {
  convId: string;
  item: ChatGalleryItem;
  index: number;
  focused: boolean;
  onFocusIndex: (index: number) => void;
}) {
  const t = useT();
  const lang = useLang();
  const dateText = new Intl.DateTimeFormat(lang, {
    day: 'numeric',
    month: 'short',
  }).format(item.at);

  return (
    <button
      type="button"
      data-ui="chat-gallery-tile"
      tabIndex={focused ? 0 : -1}
      aria-label={t('chGalGridItem', { name: item.webhook_name ?? item.author, date: dateText })}
      onFocus={() => onFocusIndex(index)}
      onClick={() =>
        void rpc('ui.chat_viewer_open_gallery', { conv: convId, index }).catch(() => {})
      }
      className="ch-gal__tile"
    >
      <MediaFace mediaId={item.id} variant="thumb" compact />
    </button>
  );
});

export const GalleryGrid = memo(function GalleryGrid({
  convId,
  items,
  onNearEnd,
}: {
  convId: string;
  items: readonly ChatGalleryItem[];
  onNearEnd: () => void;
}) {
  const t = useT();
  const [focusIdx, setFocusIdx] = useState(0);

  const getKey = useCallback(
    (item: ChatGalleryItem, idx: number) => `${item.client_id}:${item.id}:${idx}`,
    [],
  );

  const renderItem = useCallback(
    (item: ChatGalleryItem, index: number) => (
      <GalleryTile
        convId={convId}
        item={item}
        index={index}
        focused={index === focusIdx}
        onFocusIndex={setFocusIdx}
      />
    ),
    [convId, focusIdx],
  );

  return (
    <div role="grid" aria-label={t('chGalGridLabel')} className="ch-gal__grid-wrap">
      <VirtualGrid
        items={items}
        minColumnWidth={84}
        rowHeight={(colWidth) => colWidth}
        gap={4}
        overscan={4}
        height={380}
        getKey={getKey}
        renderItem={renderItem}
        onNearEnd={onNearEnd}
        className="ch-gal__vgrid"
      />
    </div>
  );
});
