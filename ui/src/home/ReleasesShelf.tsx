import { memo, useCallback } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { LibraryReleaseAlbumItem, LibraryReleaseItem } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { Link, navigate } from '../router';
import { openStar } from '../star';
import {
  Avatar,
  Button,
  Card,
  CheckIcon,
  ChevronRightIcon,
  DiscIcon,
  formatRelativeAge,
  imageProxyUrl,
  LockIcon,
  Shelf,
  Skeleton,
  SparklesIcon,
  StarIcon,
} from '../ui';
import { CardLikeLeaf } from './ArchiveStation';
import { ReleaseActions } from './HomeShelf';
import './ReleasesShelf.css';

const TEASER_HUES = [18, 200, 285, 150, 340];
const EMPTY_ITEMS: LibraryReleaseItem[] = [];

function albumKindKey(kind: string): MessageKey {
  switch (kind) {
    case 'ep':
      return 'libKindEp';
    case 'single':
      return 'libKindSingle';
    case 'compilation':
      return 'libKindCompilation';
    default:
      return 'libKindAlbum';
  }
}

const BigReleaseAlbumCard = memo(function BigReleaseAlbumCard({
  album,
}: {
  album: LibraryReleaseAlbumItem;
}) {
  const t = useT();
  const active = useSlice('player.now', (n) =>
    Boolean(n?.track && album.track_urns.includes(n.track)),
  );
  const playing = useSlice('player.now', (n) =>
    Boolean(n?.playing && n.track && album.track_urns.includes(n.track)),
  );
  const cover = imageProxyUrl(album.cover_raw, 't300x300');
  const age = formatRelativeAge(album.age);
  const kindLabel = t(albumKindKey(album.release_type));
  const count = album.track_count || album.available_track_count;
  const meta = count > 0 ? `${kindLabel} · ${t('libTracksCount', { count })}` : kindLabel;

  const onOpen = useCallback(() => {
    void rpc('ui.library_play_release_album', {
      album_id: album.album_id ?? undefined,
      sc_playlist_urn: album.sc_playlist_urn ?? undefined,
    }).catch(() => {});
  }, [album.album_id, album.sc_playlist_urn]);

  const onTitleClick = useCallback(() => {
    if (album.route) navigate(album.route);
  }, [album.route]);

  const onSubtitleClick = useCallback(() => {
    if (album.artist_route) navigate(album.artist_route);
  }, [album.artist_route]);

  return (
    <Card
      size="lg"
      dataUi="playlist-card"
      scrollKey={album.key}
      cover={cover}
      title={album.title}
      subtitle={album.artist_name}
      active={active}
      playing={playing}
      dimmed={album.heard && !active}
      glow={!album.heard}
      onOpen={onOpen}
      onTitleClick={album.route ? onTitleClick : undefined}
      onSubtitleClick={album.artist_route ? onSubtitleClick : undefined}
      topLeft={
        album.heard ? (
          <span data-scheme="dark" title={t('homeReleaseHeard')} className="hx-rel-heard">
            <CheckIcon size={12} />
          </span>
        ) : (
          <span className="hx-rel-new">{t('homeReleaseNew')}</span>
        )
      }
      bottomLeft={
        <span data-scheme="dark" className="hx-dur">
          {age ? `${meta} · ${age}` : meta}
        </span>
      }
      footerLeft={<DiscIcon size={15} />}
    />
  );
});

const BigReleaseCard = memo(function BigReleaseCard({
  urn,
  heard,
}: {
  urn: string;
  heard: boolean;
}) {
  const t = useT();
  const track = useSlice(`track:${urn}`, (tr) => tr);
  const active = useSlice('player.now', (n) => n?.track === urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === urn));

  const cover = imageProxyUrl(track?.artwork_url ?? track?.user.avatar_url, 't300x300');
  const title = track?.display.title || track?.title || '';
  const subtitle = track?.display.artist_line || track?.user.username || '';
  const primaryArtistId = track?.enrichment?.primary_artist?.id?.trim();
  const artistRoute = primaryArtistId
    ? `/artist/${encodeURIComponent(primaryArtistId)}`
    : track?.user.urn
      ? `/user/${encodeURIComponent(track.user.urn)}`
      : null;
  const age = formatRelativeAge(track?.created_at ?? track?.release_date);

  const onOpen = useCallback(() => {
    void rpc('ui.home_play_shelf', { shelf: 'releases', urn }).catch(() => {});
  }, [urn]);

  const onTitleClick = useCallback(() => {
    navigate(`/track/${encodeURIComponent(urn)}`);
  }, [urn]);

  const onSubtitleClick = useCallback(() => {
    if (artistRoute) navigate(artistRoute);
  }, [artistRoute]);

  return (
    <Card
      size="lg"
      dataUi="track-card"
      scrollKey={urn}
      cover={cover}
      title={title}
      subtitle={subtitle}
      active={active}
      playing={playing}
      dimmed={heard && !active}
      glow={!heard}
      onOpen={onOpen}
      onTitleClick={onTitleClick}
      onSubtitleClick={artistRoute ? onSubtitleClick : undefined}
      onContextMenu={(e) => openTrackMenu(e, { urn, surface: 'home' })}
      topLeft={
        heard ? (
          <span data-scheme="dark" title={t('homeReleaseHeard')} className="hx-rel-heard">
            <CheckIcon size={12} />
          </span>
        ) : (
          <span className="hx-rel-new">{t('homeReleaseNew')}</span>
        )
      }
      bottomLeft={
        age ? (
          <span data-scheme="dark" className="hx-dur">
            {age}
          </span>
        ) : undefined
      }
      footerLeft={<Avatar src={track?.user.avatar_url} alt={subtitle} size={20} />}
      footerRight={<CardLikeLeaf urn={urn} />}
    />
  );
});

export const ReleasesShelf = memo(function ReleasesShelf() {
  const t = useT();
  const caps = useCapabilities();
  const rel = useSlice('ui.home_releases', (r) => r);
  const getKey = useCallback(
    (item: LibraryReleaseItem) => (item.kind === 'album' ? item.album.key : item.track.urn),
    [],
  );
  const renderItem = useCallback(
    (item: LibraryReleaseItem) =>
      item.kind === 'album' ? (
        <BigReleaseAlbumCard album={item.album} />
      ) : (
        <BigReleaseCard urn={item.track.urn} heard={item.track.heard} />
      ),
    [],
  );

  if (rel?.locked) {
    if (!caps.payments) return null;
    return (
      <section className="hx-rel-locked">
        <div aria-hidden="true" className="hx-rel-locked__bg">
          {TEASER_HUES.map((hue) => (
            <div key={hue} className="hx-rel-locked__card">
              <div
                className="hx-rel-locked__art"
                style={{
                  background: `linear-gradient(135deg, hsl(${hue} 70% 58%), hsl(${hue + 50} 60% 38%))`,
                }}
              />
            </div>
          ))}
        </div>
        <div className="hx-rel-locked__veil">
          <span className="hx-rel-locked__icon" aria-hidden="true">
            <LockIcon size={18} />
          </span>
          <h3 className="hx-rel-locked__title">
            <SparklesIcon size={16} />
            {t('homeReleasesTitle')}
          </h3>
          <p className="hx-rel-locked__desc">{t('homeReleasesLockedWhy')}</p>
          <Button
            variant="primary"
            size="sm"
            icon={<StarIcon size={13} filled />}
            onClick={() => openStar({ intent: 'buy' })}
          >
            {t('star')}
          </Button>
        </div>
      </section>
    );
  }

  const items = rel?.items ?? EMPTY_ITEMS;
  if (!rel?.loading && !rel?.error && items.length === 0) return null;

  return (
    <section className="hx-rel">
      <div className="hx-rel__head">
        <span className="hx-rel__badge" aria-hidden="true">
          <SparklesIcon size={15} />
        </span>
        <div className="hx-rel__titles">
          <h2 className="hx-heading">
            {t('homeReleasesTitle')}
            {(rel?.unheard ?? 0) > 0 && <span className="hx-rel__pill">{rel?.unheard}</span>}
          </h2>
          <p className="hx-sub">{t('homeReleasesWhy')}</p>
        </div>
        <span className="hs-spacer" />
        <ReleaseActions count={items.length} />
        <Link to="/library/releases" className="hx-see-all">
          {t('homeSeeAll')}
          <ChevronRightIcon size={14} />
        </Link>
      </div>
      {rel?.error ? (
        <div data-ui="sync-notice" className="hs-notice">
          <span>{t('homeLoadFailed')}</span>
          <button
            type="button"
            className="hs-notice__btn"
            onClick={() => void rpc('ui.home_refresh_shelf', { shelf: 'releases' }).catch(() => {})}
          >
            {t('retry')}
          </button>
        </div>
      ) : rel?.loading && items.length === 0 ? (
        <div className="hs-skels" aria-hidden="true">
          {Array.from({ length: 6 }, (_, i) => (
            <div key={i} className="hx-skel-lg">
              <Skeleton width={188} height={188} radius={22} />
              <Skeleton width={132} height={14} radius={4} />
            </div>
          ))}
        </div>
      ) : (
        <Shelf
          items={items}
          itemWidth={188}
          gap={16}
          getKey={getKey}
          renderItem={renderItem}
          prevLabel={t('homeScrollPrev')}
          nextLabel={t('homeScrollNext')}
        />
      )}
    </section>
  );
});
