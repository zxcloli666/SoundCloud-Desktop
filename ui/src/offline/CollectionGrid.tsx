import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { OfflineCollectionItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openPlaylistMenu } from '../menu';
import { DiscIcon, imageProxyUrl, ListMusicIcon, SafeImg, useFormatBytes } from '../ui';
import './CollectionGrid.css';

const EMPTY_ITEMS: OfflineCollectionItem[] = [];

export const CollectionCover = memo(function CollectionCover({
  kind,
  artworkUrl,
  className,
}: {
  kind: 'playlist' | 'album';
  artworkUrl?: string | null;
  className: string;
}) {
  const src = imageProxyUrl(artworkUrl ?? null, 't500x500');
  return (
    <div className={`off-cover ${className}`} data-ui="artwork">
      <SafeImg
        src={src}
        alt=""
        loading="lazy"
        decoding="async"
        className="off-cover__img"
        fallback={
          <div className="off-cover__fallback">
            {kind === 'album' ? <DiscIcon size={28} /> : <ListMusicIcon size={28} />}
          </div>
        }
      />
    </div>
  );
});

const CollectionCard = memo(function CollectionCard({ item }: { item: OfflineCollectionItem }) {
  const t = useT();
  const formatBytes = useFormatBytes();
  const pct = item.total > 0 ? item.saved_count / item.total : 0;
  const complete = item.total > 0 && item.saved_count >= item.total;

  return (
    <button
      type="button"
      data-ui="playlist-card"
      onClick={() => void rpc('ui.offline_open_collection', { scope: item.scope }).catch(() => {})}
      onContextMenu={item.kind === 'playlist' ? (e) => openPlaylistMenu(e, item.scope) : undefined}
      className="off-ccard"
    >
      <div className="off-ccard__media">
        <CollectionCover
          kind={item.kind}
          artworkUrl={item.artwork_url}
          className="off-ccard__cover"
        />
        <span data-scheme="dark" className="off-ccard__kind">
          {item.kind === 'album' ? t('offKindAlbum') : t('offKindPlaylist')}
        </span>
        <div className="off-ccard__bar">
          <span
            className={complete ? 'off-ccard__fill is-done' : 'off-ccard__fill'}
            style={{ transform: `scaleX(${pct})` }}
          />
        </div>
      </div>
      <div className="off-ccard__meta">
        <div className="off-ccard__title">{item.title}</div>
        {item.author && <div className="off-ccard__author">{item.author}</div>}
        <div className="off-ccard__foot">
          <span className={complete ? 'is-done' : undefined}>
            {item.saved_count} / {item.total}
          </span>
          <span>{formatBytes(item.bytes)}</span>
        </div>
      </div>
    </button>
  );
});

export const CollectionGrid = memo(function CollectionGrid() {
  const t = useT();
  const items = useSlice('ui.offline_collections', (c) => c?.items ?? EMPTY_ITEMS);
  const hasQuery = useSlice('ui.offline_toolbar', (b) => Boolean(b?.query.trim()));

  if (items.length === 0) {
    return (
      <div className="off-empty-box">{hasQuery ? t('offSearchEmpty') : t('offPlaylistsEmpty')}</div>
    );
  }

  return (
    <div className="off-cgrid">
      {items.map((item) => (
        <CollectionCard key={item.scope} item={item} />
      ))}
    </div>
  );
});
