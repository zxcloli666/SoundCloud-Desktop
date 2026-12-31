import { memo } from 'react';
import { rpc } from '../core';
import type { SearchEntityChip } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openAlbumMenu, openArtistMenu, openPlaylistMenu } from '../menu';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import { imageProxyUrl, PlayIcon, SafeImg, Shelf } from '../ui';
import './EntityStrip.css';

const ChipItem = memo(function ChipItem({
  item,
  query,
}: {
  item: SearchEntityChip;
  query: string;
}) {
  const t = useT();
  const img = imageProxyUrl(item.image_raw, 't120x120');
  const playable = item.kind === 'artist' || item.kind === 'playlist' || item.kind === 'album';

  const onOpen = () => {
    if (query) void rpc('library.search_remember', { q: query }).catch(() => {});
    navigate(item.route);
  };

  const onPlay = (e: React.MouseEvent) => {
    e.stopPropagation();
    if (item.kind === 'artist') {
      void rpc('ui.search_play_artist', { id: item.id }).catch(() => {});
    } else if (item.kind === 'playlist' || item.kind === 'album') {
      void rpc('ui.search_play_collection', { kind: item.kind, id: item.id }).catch(() => {});
    }
  };

  return (
    <div
      className="sr-echip"
      data-ui={item.kind === 'playlist' ? 'playlist-card' : undefined}
      onContextMenu={
        item.kind === 'playlist'
          ? (e) => openPlaylistMenu(e, item.id)
          : item.kind === 'album'
            ? (e) =>
                openAlbumMenu(e, {
                  id: item.id,
                  title: item.label,
                  artist: item.sub ?? undefined,
                  coverRaw: item.image_raw,
                })
            : item.kind === 'artist' || item.kind === 'user'
              ? (e) =>
                  openArtistMenu(e, {
                    id: item.id,
                    kind: item.kind === 'artist' ? 'artist' : 'user',
                    name: item.label,
                    avatarRaw: item.image_raw,
                  })
              : undefined
      }
    >
      <button
        type="button"
        className={item.round ? 'sr-echip__art is-round' : 'sr-echip__art'}
        onClick={playable ? onPlay : onOpen}
        aria-label={playable ? `${t('play')} ${item.label}` : item.label}
      >
        <SafeImg
          src={img}
          alt=""
          loading="lazy"
          decoding="async"
          draggable={false}
          className="sr-echip__img"
          fallback={<span className="sr-echip__fb">{item.label.slice(0, 1).toUpperCase()}</span>}
        />
        {playable && (
          <span data-scheme="dark" className="sr-echip__play" aria-hidden="true">
            <PlayIcon size={12} />
          </span>
        )}
      </button>

      <button type="button" className="sr-echip__open" onClick={onOpen}>
        <span className="sr-echip__label">
          {item.kind === 'user' ? (
            <StyledNick userId={item.id} name={item.label} compact />
          ) : (
            item.label
          )}
        </span>
        {item.sub && <span className="sr-echip__sub">{item.sub}</span>}
      </button>
    </div>
  );
});

export const EntityStrip = memo(function EntityStrip({
  items,
  label,
  query,
}: {
  items: ReadonlyArray<SearchEntityChip>;
  label?: string;
  query: string;
}) {
  const t = useT();
  if (items.length === 0) return null;

  return (
    <section className="sr-estrip">
      {label && <h2 className="sr-estrip__title">{label}</h2>}
      <Shelf
        gap={10}
        prevLabel={t('homeScrollPrev')}
        nextLabel={t('homeScrollNext')}
        className="sr-estrip__shelf"
      >
        {items.map((item) => (
          <ChipItem key={item.key} item={item} query={query} />
        ))}
      </Shelf>
    </section>
  );
});
