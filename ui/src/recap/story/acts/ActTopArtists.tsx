import { memo } from 'react';
import type { RecapData } from '../../../core/gen/rpc';
import { useLang, useT } from '../../../i18n';
import { navigate } from '../../../router';
import { Avatar, CrownIcon, formatCount, imageProxyUrl, PlayIcon } from '../../../ui';
import { formatIsoDateShort, formatTopPct } from '../../types';
import type { PreviewTarget } from '../../useRecapAudio';

export const ActTopArtist = memo(function ActTopArtist({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const artist = data.topArtists[0];
  if (!artist) return null;

  const openArtist = () => {
    if (artist.canonicalId) navigate(`/artist/${encodeURIComponent(artist.canonicalId)}`);
    else if (artist.artistUrn) navigate(`/user/${encodeURIComponent(artist.artistUrn)}`);
  };

  return (
    <div className="rc-act rc-act--top-artist">
      <div className="rc-eyebrow">{t('recapTopArtistEyebrow')}</div>
      <div className="rc-artist-spot">
        <Avatar
          src={imageProxyUrl(artist.avatarUrl ?? null, 't500x500')}
          alt={artist.name}
          size={146}
        />
      </div>
      <button
        type="button"
        className="rc-title-btn"
        onClick={(e) => {
          e.stopPropagation();
          openArtist();
        }}
      >
        {artist.name}
      </button>
      {artist.topListenerPct != null && (
        <div className="rc-rank-banner">
          <CrownIcon size={15} />
          <span>{t('recapTopListenerBadge', { pct: formatTopPct(artist.topListenerPct) })}</span>
        </div>
      )}
      <div className="rc-pill-row">
        <span className="rc-pill is-accent">
          {t('recapPlaysCount', { formatted: formatCount(artist.plays) })}
        </span>
        <span className="rc-pill">
          {t('recapTopArtistShare', { pct: Math.round(artist.shareOfPlaysPct) })}
        </span>
        <span className="rc-pill">{t('recapTopArtistTracks', { count: artist.uniqueTracks })}</span>
      </div>
      <div className="rc-mono-foot">
        {t('recapTopArtistFirstMet', { date: formatIsoDateShort(lang, artist.firstPlayedAt) })}
      </div>
      {artist.topTrackUrn && artist.topTrackTitle && (
        <button
          type="button"
          className="rc-jump-btn"
          onClick={(e) => {
            e.stopPropagation();
            onPreview({
              urn: artist.topTrackUrn!,
              title: artist.topTrackTitle,
              artistName: artist.name,
              artworkUrl: artist.topTrackArtworkUrl ?? artist.avatarUrl ?? null,
              startMs: artist.topTrackHighlight?.startMs ?? 0,
              lengthMs: artist.topTrackHighlight?.lengthMs ?? 20_000,
            });
          }}
        >
          <PlayIcon size={14} />
          <span>{artist.topTrackTitle}</span>
        </button>
      )}
    </div>
  );
});

export const ActTopArtists = memo(function ActTopArtists({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const artists = data.topArtists.slice(0, 5);
  if (artists.length < 2) return null;

  return (
    <div className="rc-act rc-act--top-list" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapTopArtistsTitle')}</div>
      <div className="rc-top-list">
        {artists.map((ar, idx) => {
          const route = ar.canonicalId
            ? `/artist/${encodeURIComponent(ar.canonicalId)}`
            : ar.artistUrn
              ? `/user/${encodeURIComponent(ar.artistUrn)}`
              : null;
          return (
            <div
              key={ar.artistKey}
              className={idx === 0 ? 'rc-top-row is-first' : 'rc-top-row'}
              role={route ? 'button' : undefined}
              tabIndex={route ? 0 : undefined}
              onClick={() => route && navigate(route)}
              onPointerDown={(e) => e.stopPropagation()}
              onKeyDown={(e) => {
                if (route && (e.key === 'Enter' || e.key === ' ')) {
                  e.preventDefault();
                  navigate(route);
                }
              }}
            >
              <span className="rc-top-row__rank">0{idx + 1}</span>
              <Avatar
                src={imageProxyUrl(ar.avatarUrl ?? null, 't200x200')}
                alt={ar.name}
                size={42}
              />
              <div className="rc-top-row__copy">
                <div className="rc-top-row__name">{ar.name}</div>
                <div className="rc-top-row__sub">
                  {t('recapPlaysCount', { formatted: formatCount(ar.plays) })} ·{' '}
                  {t('recapTopArtistTracks', { count: ar.uniqueTracks })}
                </div>
              </div>
              {ar.topListenerPct != null && (
                <span className="rc-pct-chip">
                  {t('recapTopPctShort', { pct: formatTopPct(ar.topListenerPct) })}
                </span>
              )}
              {ar.topTrackUrn && (
                <button
                  type="button"
                  className="rc-top-row__play"
                  aria-label={t('recapPreview')}
                  onClick={(e) => {
                    e.stopPropagation();
                    onPreview({
                      urn: ar.topTrackUrn!,
                      title: ar.topTrackTitle ?? ar.name,
                      artistName: ar.name,
                      artworkUrl: ar.topTrackArtworkUrl ?? ar.avatarUrl ?? null,
                      startMs: ar.topTrackHighlight?.startMs ?? 0,
                      lengthMs: ar.topTrackHighlight?.lengthMs ?? 20_000,
                    });
                  }}
                >
                  <PlayIcon size={12} />
                </button>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
});
