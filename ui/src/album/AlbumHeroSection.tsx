import { type CSSProperties, memo, useCallback, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  Avatar,
  CalendarIcon,
  CheckIcon,
  ClockIcon,
  DiscIcon,
  EntityHero,
  formatDurationLong,
  HeartIcon,
  imageProxyUrl,
  LibraryIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
  SaveCollectionMenu,
  ShuffleIcon,
  SparklesIcon,
} from '../ui';
import './AlbumHeroSection.css';

function albumTypeKey(kind: string): MessageKey {
  switch (kind.toLowerCase()) {
    case 'ep':
      return 'plKindEp';
    case 'single':
      return 'plKindSingle';
    case 'compilation':
      return 'plKindCollection';
    default:
      return 'plKindAlbum';
  }
}

const AlbumPlayButtons = memo(function AlbumPlayButtons({
  disabled,
  star,
}: {
  disabled: boolean;
  star: boolean;
}) {
  const t = useT();
  const play = useSlice('ui.album_play', (s) => s);
  const activePlaying = Boolean(play?.playingFrom);

  return (
    <>
      <button
        type="button"
        data-ui="album-play"
        disabled={disabled}
        className={star ? 'alb-play-btn is-star' : 'alb-play-btn'}
        onClick={() => void rpc('ui.album_play_all', { shuffle: false }).catch(() => {})}
      >
        {activePlaying ? <PauseIcon size={16} /> : <PlayIcon size={16} />}
        <span>{activePlaying ? t('albPauseAlbum') : t('albPlayAlbum')}</span>
      </button>
      <button
        type="button"
        data-ui="album-shuffle"
        disabled={disabled}
        className="alb-pill-btn"
        onClick={() => void rpc('ui.album_play_all', { shuffle: true }).catch(() => {})}
      >
        <ShuffleIcon size={15} />
        <span>{t('shuffle')}</span>
      </button>
    </>
  );
});

const AlbumLikeButton = memo(function AlbumLikeButton({ hasUrn }: { hasUrn: boolean }) {
  const t = useT();
  const like = useSlice('ui.album_like', (s) => s);
  if (!hasUrn) return null;
  const liked = Boolean(like?.liked);

  return (
    <button
      type="button"
      data-ui="album-like"
      data-active={liked ? 'true' : undefined}
      className={liked ? 'alb-pill-btn is-liked' : 'alb-pill-btn'}
      onClick={() => void rpc('ui.album_toggle_like').catch(() => {})}
    >
      <HeartIcon size={15} filled={liked} />
      <span>{liked ? t('albSaved') : t('albSave')}</span>
    </button>
  );
});

const AlbumSaveMenu = memo(function AlbumSaveMenu() {
  const t = useT();
  const onSaveCache = useCallback(() => {
    void rpc('ui.album_save_cache').catch(() => {});
  }, []);
  const onCancelCache = useCallback(() => {
    void rpc('ui.album_cancel_cache').catch(() => {});
  }, []);
  const onExport = useCallback(
    (format: 'm4a' | 'mp3') => {
      void rpc('ui.album_export', {
        format,
        dialog: { title: t('savePickFolder') },
      }).catch(() => {});
    },
    [t],
  );
  const onCancelExport = useCallback(() => {
    void rpc('ui.album_cancel_export').catch(() => {});
  }, []);

  return (
    <SaveCollectionMenu
      sliceKey="ui.album_save"
      variant="pill"
      onCacheStart={onSaveCache}
      onCacheCancel={onCancelCache}
      onExportStart={onExport}
      onExportCancel={onCancelExport}
    />
  );
});

export const AlbumHeroSection = memo(function AlbumHeroSection() {
  const t = useT();
  const hero = useSlice('ui.album_hero', (s) => s);

  const aura = hero?.aura ?? null;
  const glow = useMemo(() => (aura ? [...aura.orbs] : []), [aura]);

  if (!hero?.loaded) return null;

  const cover = imageProxyUrl(hero.coverRaw, 't500x500');
  const starStyle = aura
    ? ({
        '--alb-aura-primary': aura.primary,
        '--alb-aura-secondary': aura.secondary,
        '--alb-aura-glow': aura.glow,
        '--alb-aura-ring': `conic-gradient(from 0deg, ${aura.ringStops.join(', ')})`,
      } as CSSProperties)
    : undefined;

  return (
    <div style={starStyle}>
      <EntityHero
        bodyDataUi="album-hero"
        star={hero.hasStar}
        glow={glow}
        media={
          <div className={hero.hasStar ? 'alb-cover is-star' : 'alb-cover'}>
            {hero.hasStar && <div className="alb-cover__ring" aria-hidden="true" />}
            <div className="alb-cover__frame" data-ui="artwork">
              <SafeImg
                src={cover}
                alt={hero.title}
                decoding="async"
                className="alb-cover__img"
                fallback={
                  <div className="alb-cover__fallback">
                    <DiscIcon size={44} />
                  </div>
                }
              />
            </div>
          </div>
        }
        badges={
          <>
            <span className="alb-badge">{t(albumTypeKey(hero.kind))}</span>
            {hero.verified && (
              <span className="alb-badge is-verified">
                <CheckIcon size={11} />
                <span>{t('albVerified')}</span>
              </span>
            )}
            {hero.hasStar && (
              <span className="alb-badge is-star">
                <SparklesIcon size={11} />
                <span>STAR</span>
              </span>
            )}
          </>
        }
        title={<h1 className={hero.hasStar ? 'alb-title is-star' : 'alb-title'}>{hero.title}</h1>}
        meta={
          <div className="alb-meta">
            <div className="alb-artists">
              {hero.primaryArtist && (
                <button
                  type="button"
                  className="alb-artist-chip is-primary"
                  onClick={() =>
                    hero.primaryArtist &&
                    navigate(`/artist/${encodeURIComponent(hero.primaryArtist.id)}`)
                  }
                >
                  <Avatar
                    src={hero.primaryArtist.avatarRaw}
                    alt={hero.primaryArtist.name}
                    size={22}
                  />
                  <span>{hero.primaryArtist.name}</span>
                </button>
              )}
              {hero.featuredArtists.slice(0, 4).map((feat) => (
                <button
                  key={feat.id}
                  type="button"
                  className="alb-artist-chip"
                  onClick={() => navigate(`/artist/${encodeURIComponent(feat.id)}`)}
                >
                  <span>{feat.name}</span>
                </button>
              ))}
            </div>

            <div className="alb-chips">
              {hero.releaseYear && (
                <span className="alb-chip">
                  <CalendarIcon size={12} />
                  <span>{hero.releaseYear}</span>
                </span>
              )}
              <span className="alb-chip">
                <LibraryIcon size={12} />
                <span>
                  {hero.availableCount < hero.trackCount
                    ? t('albAvailability', {
                        indexed: hero.availableCount,
                        total: hero.trackCount,
                      })
                    : t('albTracksCount', { count: hero.trackCount })}
                </span>
              </span>
              {hero.totalDurationMs > 0 && (
                <span className="alb-chip">
                  <ClockIcon size={12} />
                  <span>{formatDurationLong(hero.totalDurationMs)}</span>
                </span>
              )}
            </div>
          </div>
        }
        actions={
          <div className="alb-actions">
            <AlbumPlayButtons disabled={hero.availableCount === 0} star={hero.hasStar} />
            <AlbumLikeButton hasUrn={Boolean(hero.scPlaylistUrn)} />
            <AlbumSaveMenu />
          </div>
        }
      />
    </div>
  );
});
