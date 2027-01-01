import { type CSSProperties, memo, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  ArrowDownToLineIcon,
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
  ProgressRing,
  SafeImg,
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
  const activePlaying = Boolean(play?.playing_from);
  const label = activePlaying ? t('albPauseAlbum') : t('albPlayAlbum');

  return (
    <>
      <button
        type="button"
        data-ui="album-play"
        disabled={disabled}
        aria-label={label}
        title={label}
        className={star ? 'alb-play-btn is-star' : 'alb-play-btn'}
        onClick={() => void rpc('ui.album_play_all', { shuffle: false }).catch(() => {})}
      >
        {activePlaying ? <PauseIcon size={20} /> : <PlayIcon size={20} />}
      </button>
      <button
        type="button"
        data-ui="album-shuffle"
        disabled={disabled}
        aria-label={t('shuffle')}
        title={t('shuffle')}
        className="alb-pill-btn"
        onClick={() => void rpc('ui.album_play_all', { shuffle: true }).catch(() => {})}
      >
        <ShuffleIcon size={17} />
      </button>
    </>
  );
});

const AlbumLikeButton = memo(function AlbumLikeButton() {
  const t = useT();
  const like = useSlice('ui.album_like', (s) => s);
  const liked = Boolean(like?.liked);
  const label = liked ? t('albSaved') : t('albSave');

  return (
    <button
      type="button"
      data-ui="album-like"
      data-active={liked ? 'true' : undefined}
      aria-label={label}
      aria-pressed={liked}
      title={liked ? t('albSaved') : t('albSaveHint')}
      className={liked ? 'alb-pill-btn is-liked' : 'alb-pill-btn'}
      onClick={() => void rpc('ui.album_toggle_like').catch(() => {})}
    >
      <HeartIcon size={17} filled={liked} />
    </button>
  );
});

const AlbumDownloadButton = memo(function AlbumDownloadButton({ disabled }: { disabled: boolean }) {
  const t = useT();
  const save = useSlice('ui.album_save', (s) => s);
  const caching = Boolean(save?.caching);
  const total = save?.total ?? 0;
  const saved = save?.saved ?? 0;
  const complete = !caching && total > 0 && saved >= total;
  const progress = save && save.cache_total > 0 ? save.cache_done / save.cache_total : 0;
  const label = caching
    ? t('saveCacheProgress')
    : complete
      ? t('saveCacheAllSaved')
      : t('saveMenuLabel');
  const inactive = !caching && complete;

  const onClick = () => {
    if (disabled || inactive) return;
    if (caching) {
      void rpc('ui.album_cancel_cache').catch(() => {});
      return;
    }
    void rpc('ui.album_save_cache').catch(() => {});
  };

  return (
    <button
      type="button"
      data-ui="album-download"
      disabled={disabled || inactive}
      aria-label={label}
      title={label}
      className={caching || complete ? 'alb-pill-btn is-lit' : 'alb-pill-btn'}
      onClick={onClick}
    >
      <span className="alb-round-ic">
        {caching ? (
          <ProgressRing value={progress} size={18} />
        ) : complete ? (
          <CheckIcon size={16} />
        ) : (
          <ArrowDownToLineIcon size={17} />
        )}
      </span>
    </button>
  );
});

export const AlbumHeroSection = memo(function AlbumHeroSection() {
  const t = useT();
  const hero = useSlice('ui.album_hero', (s) => s);

  const aura = hero?.aura ?? null;
  const glow = useMemo(() => (aura ? [...aura.orbs] : []), [aura]);

  if (!hero?.loaded) return null;

  const cover = imageProxyUrl(hero.cover_raw, 't500x500');
  const starStyle = aura
    ? ({
        '--alb-aura-primary': aura.primary,
        '--alb-aura-secondary': aura.secondary,
        '--alb-aura-glow': aura.glow,
        '--alb-aura-ring': `conic-gradient(from 0deg, ${aura.ring_stops.join(', ')})`,
      } as CSSProperties)
    : undefined;

  return (
    <div style={starStyle}>
      <EntityHero
        bodyDataUi="album-hero"
        star={hero.has_star}
        glow={glow}
        media={
          <div className={hero.has_star ? 'alb-cover is-star' : 'alb-cover'}>
            {hero.has_star && <div className="alb-cover__ring" aria-hidden="true" />}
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
            {hero.has_star && (
              <span className="alb-badge is-star">
                <SparklesIcon size={11} />
                <span>STAR</span>
              </span>
            )}
          </>
        }
        title={<h1 className={hero.has_star ? 'alb-title is-star' : 'alb-title'}>{hero.title}</h1>}
        meta={
          <div className="alb-meta">
            <div className="alb-artists">
              {hero.primary_artist && (
                <button
                  type="button"
                  className="alb-artist-chip is-primary"
                  onClick={() =>
                    hero.primary_artist &&
                    navigate(`/artist/${encodeURIComponent(hero.primary_artist.id)}`)
                  }
                >
                  <Avatar
                    src={hero.primary_artist.avatar_raw}
                    alt={hero.primary_artist.name}
                    size={22}
                  />
                  <span>{hero.primary_artist.name}</span>
                </button>
              )}
              {hero.featured_artists.slice(0, 4).map((feat) => (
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
              {hero.release_year && (
                <span className="alb-chip">
                  <CalendarIcon size={12} />
                  <span>{hero.release_year}</span>
                </span>
              )}
              <span className="alb-chip">
                <LibraryIcon size={12} />
                <span>
                  {hero.available_count < hero.track_count
                    ? t('albAvailability', {
                        indexed: hero.available_count,
                        total: hero.track_count,
                      })
                    : t('albTracksCount', { count: hero.track_count })}
                </span>
              </span>
              {hero.total_duration_ms > 0 && (
                <span className="alb-chip">
                  <ClockIcon size={12} />
                  <span>{formatDurationLong(hero.total_duration_ms)}</span>
                </span>
              )}
            </div>
          </div>
        }
        actions={
          <div className="alb-actions">
            <AlbumPlayButtons disabled={hero.available_count === 0} star={hero.has_star} />
            <AlbumLikeButton />
            <AlbumDownloadButton disabled={hero.available_count === 0} />
          </div>
        }
      />
    </div>
  );
});
