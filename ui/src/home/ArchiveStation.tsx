import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { HomeShelfKind } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { Link, navigate } from '../router';
import {
  Card,
  ChevronRightIcon,
  formatCount,
  formatTime,
  HeartIcon,
  imageProxyUrl,
  PlaylistAddIcon,
  Shelf,
  Skeleton,
  TrackRating,
} from '../ui';
import './ArchiveStation.css';

export type ArchiveKind = 'superlikes' | 'likes' | 'recommended';

const EMPTY_URNS: string[] = [];

const ARCHIVE_META: Record<ArchiveKind, { label: MessageKey; shelf: HomeShelfKind; to?: string }> =
  {
    superlikes: { label: 'homeTabSuperliked', shelf: 'superliked', to: '/library/superlikes' },
    likes: { label: 'homeTabLiked', shelf: 'liked', to: '/library/likes' },
    recommended: { label: 'homeRecommended', shelf: 'recommended' },
  };

export const CardLikeLeaf = memo(function CardLikeLeaf({ urn }: { urn: string }) {
  const t = useT();
  const liked = useSlice(`reaction:${urn}`, (r) => Boolean(r?.liked || r?.superliked));
  const onClick = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      void rpc('library.like', { urn, on: !liked }).catch(() => {});
    },
    [urn, liked],
  );
  return (
    <button
      type="button"
      data-ui="like-button"
      data-scheme="dark"
      aria-pressed={liked}
      aria-label={liked ? t('unlike') : t('like')}
      title={liked ? t('unlike') : t('like')}
      onClick={onClick}
      className={liked ? 'hx-like is-on' : 'hx-like'}
    >
      <HeartIcon size={14} filled={liked} />
    </button>
  );
});

const ArchiveTrackCard = memo(function ArchiveTrackCard({
  urn,
  shelf,
}: {
  urn: string;
  shelf: HomeShelfKind;
}) {
  const t = useT();
  const track = useSlice(`track:${urn}`, (tr) => tr);
  const rating = useSlice(`rating:${urn}`, (r) => r ?? null);
  const active = useSlice('player.now', (n) => n?.track === urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === urn));

  const cover = imageProxyUrl(track?.artwork_url ?? track?.user.avatar_url, 't300x300');
  const title = track?.display.title || track?.title || '';
  const subtitle = track?.display.artistLine || track?.user.username || '';
  const duration = track && track.duration > 0 ? formatTime(track.duration / 1000) : null;
  const plays =
    track?.playback_count != null
      ? t('homePlaysCount', { count: formatCount(track.playback_count) })
      : undefined;
  const hasVideo = Boolean(track?.videos && track.videos.length > 0);

  const onOpen = useCallback(() => {
    void rpc('ui.home_play_shelf', { shelf, urn }).catch(() => {});
  }, [shelf, urn]);

  const onTitleClick = useCallback(() => {
    navigate(`/track/${encodeURIComponent(urn)}`);
  }, [urn]);

  const onAddPlaylist = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      void rpc('ui.open_playlist_picker', { urn }).catch(() => {});
    },
    [urn],
  );

  return (
    <Card
      size="md"
      dataUi="track-card"
      scrollKey={urn}
      cover={cover}
      title={title}
      subtitle={subtitle}
      meta={plays}
      active={active}
      playing={playing}
      onOpen={onOpen}
      onTitleClick={onTitleClick}
      onContextMenu={(e) => openTrackMenu(e, { urn, surface: 'home' })}
      action={<CardLikeLeaf urn={urn} />}
      topRight={
        <button
          type="button"
          data-scheme="dark"
          aria-label={t('addToPlaylist')}
          title={t('addToPlaylist')}
          onClick={onAddPlaylist}
          className="hx-corner-btn"
        >
          <PlaylistAddIcon size={14} />
        </button>
      }
      bottomLeft={<TrackRating rating={rating} hasVideo={hasVideo} onArt />}
      bottomRight={
        duration ? (
          <span data-scheme="dark" className="hx-dur">
            {duration}
          </span>
        ) : undefined
      }
    />
  );
});

const SubShelf = memo(function SubShelf({ index, kind }: { index: string; kind: ArchiveKind }) {
  const t = useT();
  const data = useSlice('ui.home_archive', (a) => a?.[kind]);
  const meta = ARCHIVE_META[kind];
  const urns = data?.urns ?? EMPTY_URNS;
  const getKey = useCallback((urn: string) => urn, []);
  const renderItem = useCallback(
    (urn: string) => <ArchiveTrackCard urn={urn} shelf={meta.shelf} />,
    [meta.shelf],
  );

  if (!data?.loading && !data?.error && urns.length === 0) return null;

  return (
    <div className="hx-subshelf">
      <div className="hx-subshelf__head">
        <span className="hx-subshelf__idx">{index}</span>
        <span className="hx-subshelf__label">{t(meta.label)}</span>
        <span className="hx-subshelf__rule" />
        {meta.to && (
          <Link to={meta.to} className="hx-see-all">
            {t('homeSeeAll')}
            <ChevronRightIcon size={14} />
          </Link>
        )}
      </div>
      {data?.error ? (
        <div data-ui="sync-notice" className="hs-notice">
          <span>{t('homeLoadFailed')}</span>
          <button
            type="button"
            className="hs-notice__btn"
            onClick={() => void rpc('ui.home_refresh_shelf', { shelf: meta.shelf }).catch(() => {})}
          >
            {t('retry')}
          </button>
        </div>
      ) : data?.loading && urns.length === 0 ? (
        <div className="hs-skels" aria-hidden="true">
          {Array.from({ length: 7 }, (_, i) => (
            <div key={i} className="hx-skel-md">
              <Skeleton width={176} height={176} radius={16} />
              <Skeleton width={120} height={14} radius={4} />
            </div>
          ))}
        </div>
      ) : (
        <Shelf
          items={urns}
          itemWidth={176}
          gap={16}
          getKey={getKey}
          renderItem={renderItem}
          prevLabel={t('homeScrollPrev')}
          nextLabel={t('homeScrollNext')}
        />
      )}
    </div>
  );
});

export const ArchiveStation = memo(function ArchiveStation({
  shelves,
  titled,
}: {
  shelves: ReadonlyArray<ArchiveKind>;
  titled: boolean;
}) {
  const t = useT();
  return (
    <section className="hx-archive">
      {titled && (
        <div className="hx-archive__head">
          <h2 className="hx-heading">{t('homeArchiveTitle')}</h2>
          <p className="hx-sub">{t('homeArchiveWhy')}</p>
        </div>
      )}
      <div className="hx-archive__list">
        {shelves.map((kind, i) => (
          <SubShelf key={kind} index={String(i + 1).padStart(2, '0')} kind={kind} />
        ))}
      </div>
    </section>
  );
});
