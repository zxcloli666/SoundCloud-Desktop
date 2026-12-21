import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { openPlaylistMenu, openTrackMenu } from '../menu';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import {
  ChevronRightIcon,
  formatCount,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  PreviewRing,
  SafeImg,
  Skeleton,
  UserIcon,
} from '../ui';

export const FeaturedPin = memo(function FeaturedPin() {
  const t = useT();
  const data = useSlice('ui.discover_featured', (v) => v);
  const item = data?.item;
  const activeUrn = item?.kind === 'track' ? item.urn : null;
  const playState = useSlice('player.now', (n) =>
    !activeUrn || n?.track !== activeUrn ? 0 : n.playing ? 2 : 1,
  );

  const onAction = useCallback(() => {
    if (!item) return;
    if (item.kind === 'user') {
      navigate(`/user/${encodeURIComponent(item.urn)}`);
      return;
    }
    void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
    if (playState > 0) {
      void rpc('player.toggle').catch(() => {});
      return;
    }
    void rpc('ui.discover_play_featured').catch(() => {});
  }, [item, playState]);

  if (data?.loading) {
    return (
      <div data-ui="discover-featured" className="at-feat-pin is-loading">
        <Skeleton width={50} height={50} radius={10} />
        <div className="at-feat-copy">
          <Skeleton width={68} height={9} radius={999} />
          <Skeleton width="78%" height={13} radius={999} />
          <Skeleton width="52%" height={10} radius={999} />
        </div>
        <Skeleton width={34} height={34} radius={999} />
      </div>
    );
  }

  if (!item) return null;

  const coverRaw = item.kind === 'user' ? item.avatar_raw : item.cover_raw;
  const cover = imageProxyUrl(coverRaw, 't200x200');
  const title = item.kind === 'user' ? item.username : item.title;
  const subParts: string[] = [];
  if (item.kind === 'track') {
    if (item.artist) subParts.push(item.artist);
    if (item.plays > 0) subParts.push(formatCount(item.plays));
  } else if (item.kind === 'playlist') {
    if (item.author) subParts.push(item.author);
    if (item.track_count > 0) subParts.push(t('discTracksCount', { count: item.track_count }));
  } else if (item.followers != null) {
    subParts.push(`${formatCount(item.followers)} ${t('discFollowers')}`);
  }

  const trackArtistRoute =
    item.kind === 'track'
      ? (item.artist_route ??
        (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null))
      : null;

  return (
    <div
      data-ui="discover-featured"
      role="button"
      tabIndex={0}
      className="at-feat-pin"
      onClick={onAction}
      onMouseEnter={
        item.kind === 'track'
          ? () =>
              void rpc('ui.hover_track', { urn: item.urn, preview: true, hard: false }).catch(
                () => {},
              )
          : undefined
      }
      onMouseLeave={
        item.kind === 'track'
          ? () =>
              void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {})
          : undefined
      }
      onContextMenu={
        item.kind === 'track'
          ? (e) => openTrackMenu(e, { urn: item.urn, surface: 'discover' })
          : item.kind === 'playlist'
            ? (e) => openPlaylistMenu(e, item.urn)
            : undefined
      }
      onKeyDown={(e) => {
        if (e.target !== e.currentTarget) return;
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          onAction();
        }
      }}
    >
      <span className="at-feat-art">
        <SafeImg
          data-ui="artwork"
          src={cover}
          alt=""
          decoding="async"
          fallback={item.kind === 'user' ? <UserIcon size={20} /> : <MusicNoteIcon size={20} />}
        />
        {item.kind === 'track' && <PreviewRing urn={item.urn} radius={10} />}
      </span>
      <span className="at-feat-copy">
        <span className="at-feat-kicker">{t('discFeaturedKicker')}</span>
        <span className="at-feat-name">
          {item.kind === 'user' ? <StyledNick userId={item.urn} name={title} compact /> : title}
        </span>
        {item.kind === 'track' && item.artist && trackArtistRoute ? (
          <span className="at-feat-by">
            <button
              type="button"
              data-ui="artist-name"
              className="at-feat-by__link"
              onClick={(e) => {
                e.stopPropagation();
                navigate(trackArtistRoute);
              }}
            >
              {item.artist}
            </button>
            {item.plays > 0 && ` · ${formatCount(item.plays)}`}
          </span>
        ) : (
          subParts.length > 0 && <span className="at-feat-by">{subParts.join(' · ')}</span>
        )}
      </span>
      <button
        type="button"
        data-ui="play-button"
        className="at-feat-play"
        aria-label={title}
        onClick={(e) => {
          e.stopPropagation();
          onAction();
        }}
      >
        {item.kind === 'user' ? (
          <ChevronRightIcon size={14} />
        ) : playState === 2 ? (
          <PauseIcon size={13} />
        ) : (
          <PlayIcon size={13} />
        )}
      </button>
    </div>
  );
});
