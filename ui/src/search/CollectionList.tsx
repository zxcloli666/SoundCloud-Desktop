import { memo, useCallback, useState } from 'react';
import { rpc } from '../core';
import type { SearchCollectionItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openAlbumMenu, openPlaylistMenu } from '../menu';
import { navigate } from '../router';
import { imageProxyUrl, PlayIcon, SafeImg } from '../ui';
import './CollectionList.css';

const CollectionRow = memo(function CollectionRow({
  item,
  index,
  query,
}: {
  item: SearchCollectionItem;
  index: number;
  query: string;
}) {
  const t = useT();
  const [busy, setBusy] = useState(false);
  const cover = imageProxyUrl(item.cover_raw, 't300x300');

  const onPlay = useCallback(() => {
    if (busy) return;
    setBusy(true);
    void rpc('ui.search_play_collection', { kind: item.kind, id: item.id })
      .catch(() => {})
      .finally(() => setBusy(false));
  }, [busy, item.id, item.kind]);

  const onOpen = useCallback(() => {
    if (query) void rpc('library.search_remember', { q: query }).catch(() => {});
    navigate(item.route);
  }, [item.route, query]);

  return (
    <div
      className="sr-col-row"
      data-ui={item.kind === 'playlist' ? 'playlist-card' : 'card'}
      onContextMenu={
        item.kind === 'playlist'
          ? (e) => openPlaylistMenu(e, item.id)
          : (e) =>
              openAlbumMenu(e, {
                id: item.id,
                title: item.title,
                artist: item.author ?? undefined,
                coverRaw: item.cover_raw,
              })
      }
    >
      <span className="sr-col-row__idx">{index + 1}</span>
      <button
        type="button"
        data-ui="artwork"
        className="sr-col-row__art"
        aria-label={`${t('play')} ${item.title}`}
        onClick={onPlay}
      >
        <SafeImg
          src={cover}
          alt=""
          loading="lazy"
          decoding="async"
          draggable={false}
          className="sr-col-row__img"
          fallback={<span className="sr-col-row__fb">{item.title.slice(0, 1).toUpperCase()}</span>}
        />
        <span data-scheme="dark" className={busy ? 'sr-col-row__play is-busy' : 'sr-col-row__play'}>
          {busy ? <span className="sr-col-row__spin" /> : <PlayIcon size={15} />}
        </span>
      </button>

      <button type="button" className="sr-col-row__info" onClick={onOpen}>
        <span className="sr-col-row__title">{item.title}</span>
        {item.author && <span className="sr-col-row__author">{item.author}</span>}
      </button>

      {(item.year != null || item.track_count != null) && (
        <span className="sr-col-row__meta">
          {item.year != null ? item.year : `${item.track_count}`}
        </span>
      )}
    </div>
  );
});

export const CollectionList = memo(function CollectionList({
  items,
  query,
}: {
  items: ReadonlyArray<SearchCollectionItem>;
  query: string;
}) {
  return (
    <div className="sr-col-wrap">
      <div className="sr-col-box">
        {items.map((item, i) => (
          <CollectionRow key={item.key} item={item} index={i} query={query} />
        ))}
      </div>
    </div>
  );
});
