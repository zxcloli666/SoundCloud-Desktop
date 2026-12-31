import { type CSSProperties, type MouseEvent, memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { SearchPlaySource, SearchTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import { type SelectionKey, useRowSelect } from '../selection';
import {
  imageProxyUrl,
  MomentsIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  PreviewRing,
  SafeImg,
  SparklesIcon,
  TrackHeartButton,
} from '../ui';
import './CoverTile.css';

function hashUrn(s: string): number {
  let h = 2166136261;
  for (let i = 0; i < s.length; i += 1) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

const TileLikeLeaf = memo(function TileLikeLeaf({ urn }: { urn: string }) {
  return <TrackHeartButton urn={urn} size={14} className="sr-tile__act sr-tile__act--like" />;
});

export const CoverTile = memo(function CoverTile({
  item,
  source,
  selectionKey,
  vibe = false,
  hero = false,
  moments = false,
  style,
}: {
  item: SearchTrackItem;
  source: SearchPlaySource;
  selectionKey?: SelectionKey | null;
  vibe?: boolean;
  hero?: boolean;
  moments?: boolean;
  style?: CSSProperties;
}) {
  const t = useT();
  const playState = useSlice('player.now', (n) => (n?.track !== item.urn ? 0 : n.playing ? 2 : 1));
  const alwaysShowLabels = useSlice(
    'settings.desktop',
    (s) => s?.search_tiles_always_show_labels ?? true,
  );
  const select = useRowSelect(selectionKey, item.urn);
  const active = playState > 0;
  const playing = playState === 2;
  const cover = imageProxyUrl(item.cover_raw, hero ? 't500x500' : 't300x300');

  const h = hashUrn(item.urn);
  const breathStyle: CSSProperties = {
    animationDuration: `${7 + (h % 35) / 10}s`,
    animationDelay: `${-((h % 90) / 10)}s`,
  };

  const onEnter = useCallback(() => {
    void rpc('ui.search_hover', { urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.search_hover', { urn: null }).catch(() => {});
  }, []);

  const onPlay = useCallback(() => {
    void rpc('ui.search_play_track', { source, urn: item.urn }).catch(() => {});
  }, [item.urn, source]);

  const onMoments = useCallback(
    (e: MouseEvent) => {
      e.stopPropagation();
      void rpc('ui.search_hover', { urn: null }).catch(() => {});
      void rpc('library.search_from', { urn: item.urn, moments: true }).catch(() => {});
    },
    [item.urn],
  );

  const onContextMenu = useCallback(
    (e: MouseEvent) => {
      openTrackMenu(e, {
        urn: item.urn,
        surface: 'search',
        selectionKey,
      });
    },
    [item.urn, selectionKey],
  );

  const cls = [
    'sr-tile',
    vibe && 'is-vibe',
    hero && 'is-hero',
    alwaysShowLabels && 'is-labeled',
    active && 'is-active',
    playing && 'is-playing',
  ]
    .filter(Boolean)
    .join(' ');

  const artistRoute =
    item.artist_route ?? (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);

  return (
    <div
      data-ui="track-card"
      data-active={active ? 'true' : undefined}
      data-picked={select['data-picked']}
      className={cls}
      style={style}
      onClickCapture={select.onClickCapture}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      onContextMenu={onContextMenu}
    >
      {vibe && <span className="sr-tile__halo" aria-hidden="true" />}
      <div className="sr-tile__breath" style={breathStyle}>
        <div className="sr-tile__lift">
          <button
            type="button"
            data-ui="artwork"
            className="sr-tile__hit"
            aria-label={item.title}
            onClick={onPlay}
          >
            <SafeImg
              src={cover}
              alt=""
              loading="lazy"
              decoding="async"
              draggable={false}
              className="sr-tile__img"
              fallback={
                <span className="sr-tile__fb" aria-hidden="true">
                  <MusicNoteIcon size={hero ? 30 : 22} />
                </span>
              }
            />

            {item.matched_line && (
              <span className="sr-tile__quote">
                <span>{item.matched_line}</span>
              </span>
            )}

            {vibe && (
              <span className="sr-tile__vibe-icon" aria-hidden="true">
                <SparklesIcon size={hero ? 16 : 12} />
              </span>
            )}

            <span className="sr-tile__play" aria-hidden="true">
              {playing ? <PauseIcon size={hero ? 17 : 13} /> : <PlayIcon size={hero ? 17 : 13} />}
            </span>
          </button>

          {!item.matched_line && (
            <span className="sr-tile__cap">
              <span data-ui="track-title" className="sr-tile__title">
                {item.title}
              </span>
              {artistRoute ? (
                <button
                  type="button"
                  data-ui="artist-name"
                  className="sr-tile__artist sr-tile__artist--link"
                  onClick={(e) => {
                    e.stopPropagation();
                    navigate(artistRoute);
                  }}
                >
                  {item.artist}
                </button>
              ) : (
                <span data-ui="artist-name" className="sr-tile__artist">
                  {item.artist}
                </span>
              )}
            </span>
          )}

          <TileLikeLeaf urn={item.urn} />

          {moments && (
            <button
              type="button"
              data-ui="moments-from-here"
              title={t('searchViewFromHere')}
              aria-label={t('searchViewFromHere')}
              className="sr-tile__act sr-tile__act--moments"
              onClick={onMoments}
            >
              <MomentsIcon size={14} />
            </button>
          )}
        </div>
        {active && <span className="sr-tile__active-ring" aria-hidden="true" />}
        <PreviewRing urn={item.urn} radius={7} className="sr-tile__ring" />
      </div>
    </div>
  );
});
