import { memo, useCallback } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { HomeShelfItem, HomeShelfKind } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openArtistMenu, openPlaylistMenu, openTrackMenu } from '../menu';
import { navigate } from '../router';
import { openStar } from '../star';
import {
  Button,
  Card,
  CheckIcon,
  formatCount,
  formatRelativeAge,
  HeartIcon,
  imageProxyUrl,
  LockIcon,
  StarIcon,
  SuperHeart,
  TrackRating,
} from '../ui';
import './ShelfCards.css';

const TEASER_HUES = [18, 200, 285, 150, 340];
const TEASER_TILES = Array.from(
  { length: 14 },
  (_, i) => (TEASER_HUES[i % TEASER_HUES.length] ?? 18) + Math.floor(i / TEASER_HUES.length) * 24,
);

const RemoveAction = memo(function RemoveAction({
  urn,
  kind,
}: {
  urn: string;
  kind: 'like' | 'superlike' | 'playlist';
}) {
  const t = useT();
  const label = kind === 'superlike' ? t('homeRemoveSuperlike') : t('homeRemoveLiked');
  const onClick = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      if (kind === 'superlike') {
        void rpc('ui.superlike_track', { urn, on: false }).catch(() => {});
      } else if (kind === 'playlist') {
        void rpc('library.like_playlist', { urn, on: false }).catch(() => {});
      } else {
        void rpc('ui.like_track', { urn, on: false }).catch(() => {});
      }
    },
    [urn, kind],
  );

  return (
    <button
      type="button"
      data-scheme="dark"
      aria-label={label}
      title={label}
      onClick={onClick}
      className="hs-act"
    >
      {kind === 'superlike' ? <SuperHeart size={12} /> : <HeartIcon size={12} filled />}
    </button>
  );
});

export const TrackShelfCard = memo(function TrackShelfCard({
  item,
  shelf,
  removes,
}: {
  item: HomeShelfItem;
  shelf: HomeShelfKind;
  removes?: 'like' | 'superlike';
}) {
  const active = useSlice('player.now', (n) => n?.track === item.urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.urn));
  const cover = imageProxyUrl(item.cover_raw, 't300x300');

  const onOpen = useCallback(() => {
    void rpc('ui.home_play_shelf', { shelf, urn: item.urn }).catch(() => {});
  }, [shelf, item.urn]);

  const onTitleClick = useCallback(() => {
    navigate(`/track/${encodeURIComponent(item.urn)}`);
  }, [item.urn]);

  const onSubtitleClick = useCallback(() => {
    if (item.artist_route) navigate(item.artist_route);
  }, [item.artist_route]);

  return (
    <Card
      size="sm"
      dataUi="shelf-card"
      scrollKey={item.urn}
      cover={cover}
      title={item.title}
      subtitle={item.subtitle}
      active={active}
      playing={playing}
      onOpen={onOpen}
      onTitleClick={onTitleClick}
      onSubtitleClick={item.artist_route ? onSubtitleClick : undefined}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'home' })}
      bottomLeft={<TrackRating rating={item.rating} hasVideo={item.has_video} onArt />}
      downloadedUrn={item.urn}
      action={removes ? <RemoveAction urn={item.urn} kind={removes} /> : undefined}
    />
  );
});

export const ReleaseShelfCard = memo(function ReleaseShelfCard({ item }: { item: HomeShelfItem }) {
  const t = useT();
  const active = useSlice('player.now', (n) => n?.track === item.urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.urn));
  const cover = imageProxyUrl(item.cover_raw, 't300x300');
  const age = formatRelativeAge(item.age);

  const onOpen = useCallback(() => {
    void rpc('ui.home_play_shelf', { shelf: 'releases', urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const onTitleClick = useCallback(() => {
    navigate(`/track/${encodeURIComponent(item.urn)}`);
  }, [item.urn]);

  const onSubtitleClick = useCallback(() => {
    if (item.artist_route) navigate(item.artist_route);
  }, [item.artist_route]);

  return (
    <Card
      size="sm"
      dataUi="shelf-card"
      scrollKey={item.urn}
      cover={cover}
      title={item.title}
      subtitle={item.subtitle}
      active={active}
      playing={playing}
      dimmed={item.heard && !active}
      onOpen={onOpen}
      onTitleClick={onTitleClick}
      onSubtitleClick={item.artist_route ? onSubtitleClick : undefined}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'home' })}
      topLeft={
        item.heard ? (
          <span data-scheme="dark" title={t('homeReleaseHeard')} className="hs-heard">
            <CheckIcon size={10} />
          </span>
        ) : (
          <span
            role="img"
            aria-label={t('homeReleaseNew')}
            title={t('homeReleaseNew')}
            className="hs-new-dot"
          />
        )
      }
      bottomLeft={
        age ? (
          <span data-scheme="dark" className="hs-age">
            {age}
          </span>
        ) : undefined
      }
      bottomRight={<TrackRating rating={item.rating} hasVideo={item.has_video} onArt />}
      downloadedUrn={item.urn}
    />
  );
});

export const ArtistShelfCard = memo(function ArtistShelfCard({ item }: { item: HomeShelfItem }) {
  const t = useT();
  const cover = imageProxyUrl(item.cover_raw, 't300x300');
  const subtitle =
    item.count != null ? t('homeFollowers', { value: formatCount(item.count) }) : undefined;

  const onOpen = useCallback(() => {
    navigate(`/user/${encodeURIComponent(item.urn)}`);
  }, [item.urn]);

  return (
    <Card
      size="sm"
      dataUi="shelf-card"
      scrollKey={item.urn}
      round
      cover={cover}
      title={item.title}
      subtitle={subtitle}
      showPlayOverlay={false}
      onOpen={onOpen}
      onContextMenu={(e) =>
        openArtistMenu(e, {
          id: item.urn,
          kind: 'user',
          name: item.title,
          avatarRaw: item.cover_raw,
        })
      }
    />
  );
});

export const PlaylistShelfCard = memo(function PlaylistShelfCard({
  item,
}: {
  item: HomeShelfItem;
}) {
  const cover = imageProxyUrl(item.cover_raw, 't300x300');

  const onOpen = useCallback(() => {
    navigate(`/playlist/${encodeURIComponent(item.urn)}`);
  }, [item.urn]);

  return (
    <Card
      size="sm"
      dataUi="shelf-card"
      scrollKey={item.urn}
      cover={cover}
      title={item.title}
      subtitle={item.subtitle || undefined}
      showPlayOverlay={false}
      onOpen={onOpen}
      onContextMenu={(e) => openPlaylistMenu(e, item.urn)}
      action={<RemoveAction urn={item.urn} kind="playlist" />}
    />
  );
});

export const ReleaseTeaser = memo(function ReleaseTeaser() {
  const t = useT();
  const caps = useCapabilities();
  if (!caps.payments) return null;
  return (
    <div data-ui="shelf-locked" className="hs-locked">
      <div aria-hidden="true" className="hs-locked__tiles">
        {TEASER_TILES.map((hue, idx) => (
          <div key={idx} className="hs-locked__tile">
            <div
              className="hs-locked__art"
              style={{
                background: `linear-gradient(135deg, hsl(${hue} 70% 58%), hsl(${hue + 50} 60% 38%))`,
              }}
            />
            <div className="hs-locked__line" />
          </div>
        ))}
      </div>
      <div className="hs-locked__veil">
        <span className="hs-locked__icon" aria-hidden="true">
          <LockIcon size={16} />
        </span>
        <div className="hs-locked__copy">
          <p className="hs-locked__title">{t('homeReleasesTitle')}</p>
          <p className="hs-locked__desc">{t('homeReleasesLockedWhy')}</p>
        </div>
        <Button
          variant="primary"
          size="sm"
          icon={<StarIcon size={13} filled />}
          onClick={() => openStar({ intent: 'buy' })}
        >
          {t('star')}
        </Button>
      </div>
    </div>
  );
});
