import { Fragment, memo } from 'react';
import { rpc, useSlice } from '../core';
import type { TrackLinkItem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import {
  Avatar,
  DiscIcon,
  EntityHero,
  imageProxyUrl,
  PauseIcon,
  PlayIcon,
  SafeImg,
  TrackRating,
  VideoLoadMark,
  VideoSlot,
} from '../ui';
import { TrackActionRail } from './TrackActionRail';
import { TrackWaveformSection } from './TrackWaveform';
import './TrackHeroSection.css';

const UPLOAD_KIND_KEYS: Record<string, MessageKey> = {
  reupload: 'trUploadReupload',
  cover: 'trUploadCover',
  remix: 'trUploadRemix',
  live: 'trUploadLive',
  snippet: 'trUploadSnippet',
  edit: 'trUploadEdit',
  nightcore: 'trUploadNightcore',
  slowed: 'trUploadSlowed',
  sped_up: 'trUploadSpedUp',
  mashup: 'trUploadMashup',
  instrumental: 'trUploadInstrumental',
  acapella: 'trUploadAcapella',
  bootleg: 'trUploadBootleg',
};

const TrackCover = memo(function TrackCover({
  urn,
  title,
  coverUrl,
  hasVideo,
}: {
  urn: string | null;
  title: string;
  coverUrl: string | null;
  hasVideo: boolean;
}) {
  const isCurrent = useSlice('ui.track_play', (p) => p?.is_current ?? false);
  const isPlaying = useSlice('ui.track_play', (p) => p?.is_playing ?? false);
  const videoOpaque = useSlice(
    'video.now',
    (v) => v?.host === 'room' && (v.curtain?.opaque ?? false),
  );
  const src = imageProxyUrl(coverUrl, 't500x500');

  return (
    <button
      type="button"
      data-ui="artwork"
      aria-label={title}
      onClick={() => void rpc('ui.track_play').catch(() => {})}
      onContextMenu={urn ? (e) => openTrackMenu(e, { urn, surface: 'track' }) : undefined}
      className={videoOpaque && isCurrent ? 'tr-cover is-video-live' : 'tr-cover'}
    >
      <SafeImg
        src={src}
        alt={title}
        draggable={false}
        className="tr-cover__img"
        fallback={
          <span className="tr-cover__fallback" aria-hidden="true">
            <DiscIcon size={64} />
          </span>
        }
      />
      {hasVideo && (
        <div
          data-ui="track-cover-video"
          data-leaving={isCurrent ? undefined : ''}
          className="tr-cover__video"
        >
          <VideoSlot host="room" active={isCurrent} />
        </div>
      )}
      {hasVideo && isCurrent && <VideoLoadMark host="room" className="tr-cover__vload" />}
      <span
        data-scheme="dark"
        className={isPlaying && !videoOpaque ? 'tr-cover__overlay is-visible' : 'tr-cover__overlay'}
      >
        <span className="tr-cover__disc">
          {isPlaying ? <PauseIcon size={24} /> : <PlayIcon size={24} />}
        </span>
      </span>
    </button>
  );
});

const InlineLinks = memo(function InlineLinks({ items }: { items: ReadonlyArray<TrackLinkItem> }) {
  return (
    <>
      {items.map((item, idx) => (
        <Fragment key={`${item.name}-${idx}`}>
          {idx > 0 && ', '}
          {item.target ? (
            <button
              type="button"
              className="tr-credit-link"
              onClick={() => item.target && navigate(item.target)}
            >
              {item.name}
            </button>
          ) : (
            <span>{item.name}</span>
          )}
        </Fragment>
      ))}
    </>
  );
});

export const TrackHeroSection = memo(function TrackHeroSection({
  onEdit,
  onDelete,
}: {
  onEdit: () => void;
  onDelete: () => void;
}) {
  const t = useT();
  const hero = useSlice('ui.track_hero', (h) => h);
  if (!hero?.loaded) return null;

  const pa = hero.primary_artist;
  const kindKey = pa.upload_kind ? UPLOAD_KIND_KEYS[pa.upload_kind] : undefined;
  const hasSubline =
    hero.feat_artists.length > 0 ||
    hero.remixers.length > 0 ||
    hero.producers.length > 0 ||
    Boolean(hero.uploader);

  return (
    <EntityHero
      bodyDataUi="track-hero"
      glow={hero.glow}
      media={
        <TrackCover
          urn={hero.urn}
          title={hero.title}
          coverUrl={hero.cover_url}
          hasVideo={hero.has_video}
        />
      }
      badges={
        <>
          <TrackRating rating={hero.rating} hasVideo={hero.has_video} />
          {hero.genre && <span className="ui-hero__chip">{hero.genre}</span>}
          {hero.year != null && <span className="ui-hero__chip tr-num">{hero.year}</span>}
          {hero.album_title && hero.album_target && (
            <button
              type="button"
              className="ui-hero__chip tr-album-chip"
              title={t('trOpenAlbum', { title: hero.album_title })}
              onClick={() => hero.album_target && navigate(hero.album_target)}
            >
              <DiscIcon size={11} />
              <span className="tr-album-chip__txt">{hero.album_title}</span>
            </button>
          )}
        </>
      }
      title={<h1>{hero.title}</h1>}
      subtitle={
        <div className="tr-artist-block">
          <div className="tr-artist-row">
            {pa.avatar_url && (
              <button
                type="button"
                className="tr-artist-av"
                onClick={() => pa.target && navigate(pa.target)}
              >
                <Avatar src={imageProxyUrl(pa.avatar_url, 'small')} alt={pa.name} size={28} />
              </button>
            )}
            {pa.target ? (
              <button
                type="button"
                data-ui="artist-name"
                className="tr-artist-name"
                onClick={() => pa.target && navigate(pa.target)}
              >
                {pa.target.startsWith('/user/') ? (
                  <StyledNick
                    userId={decodeURIComponent(pa.target.slice('/user/'.length))}
                    name={pa.name}
                    compact
                  />
                ) : (
                  pa.name
                )}
              </button>
            ) : (
              <span data-ui="artist-name" className="tr-artist-name">
                {pa.name}
              </span>
            )}
            {pa.enriched && pa.verified && (
              <span
                className="tr-artist-ver is-ok"
                title={t('trVerifiedArtist', {
                  confidence: (pa.confidence ?? 0).toFixed(2),
                })}
              >
                ✓
              </span>
            )}
            {pa.enriched && !pa.verified && (
              <span
                className="tr-artist-ver"
                title={t('trUnverifiedArtist', {
                  confidence: (pa.confidence ?? 0).toFixed(2),
                })}
              >
                ?
              </span>
            )}
            {pa.upload_kind && (
              <span className="tr-upload-kind">{kindKey ? t(kindKey) : pa.upload_kind}</span>
            )}
          </div>

          {hasSubline && (
            <div className="tr-credits-sub">
              {hero.feat_artists.length > 0 && (
                <span>
                  {t('trFeat')} <InlineLinks items={hero.feat_artists} />
                </span>
              )}
              {hero.remixers.length > 0 && (
                <span>
                  {hero.feat_artists.length > 0 && ' · '}
                  <InlineLinks items={hero.remixers} /> {t('trRemix')}
                </span>
              )}
              {hero.producers.length > 0 && (
                <span>
                  {(hero.feat_artists.length > 0 || hero.remixers.length > 0) && ' · '}
                  {t('trProd')} <InlineLinks items={hero.producers} />
                </span>
              )}
              {hero.uploader && (
                <span>
                  {(hero.feat_artists.length > 0 ||
                    hero.remixers.length > 0 ||
                    hero.producers.length > 0) &&
                    ' · '}
                  {hero.uploader.target ? (
                    <button
                      type="button"
                      className="tr-credit-link"
                      onClick={() => hero.uploader?.target && navigate(hero.uploader.target)}
                    >
                      {t('trUploadedBy', { name: hero.uploader.name })}
                    </button>
                  ) : (
                    t('trUploadedBy', { name: hero.uploader.name })
                  )}
                </span>
              )}
            </div>
          )}
        </div>
      }
      actions={<TrackActionRail hero={hero} onEdit={onEdit} onDelete={onDelete} />}
      footer={
        <ProfileScope id="track-waveform">
          <TrackWaveformSection />
        </ProfileScope>
      }
    />
  );
});
