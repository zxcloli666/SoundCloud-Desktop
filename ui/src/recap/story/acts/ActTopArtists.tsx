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
  const artist = data.top_artists[0];
  if (!artist) return null;

  const openArtist = () => {
    if (artist.canonical_id) navigate(`/artist/${encodeURIComponent(artist.canonical_id)}`);
    else if (artist.artist_urn) navigate(`/user/${encodeURIComponent(artist.artist_urn)}`);
  };

  return (
    <div className="rc-act rc-act--top-artist">
      <div className="rc-eyebrow">{t('recapTopArtistEyebrow')}</div>
      <div className="rc-artist-spot">
        <Avatar
          src={imageProxyUrl(artist.avatar_url ?? null, 't500x500')}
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
      {artist.top_listener_pct != null && (
        <div className="rc-rank-banner">
          <CrownIcon size={15} />
          <span>{t('recapTopListenerBadge', { pct: formatTopPct(artist.top_listener_pct) })}</span>
        </div>
      )}
      <div className="rc-pill-row">
        <span className="rc-pill is-accent">
          {t('recapPlaysCount', { formatted: formatCount(artist.plays) })}
        </span>
        <span className="rc-pill">
          {t('recapTopArtistShare', { pct: Math.round(artist.share_of_plays_pct) })}
        </span>
        <span className="rc-pill">
          {t('recapTopArtistTracks', { count: artist.unique_tracks })}
        </span>
      </div>
      <div className="rc-mono-foot">
        {t('recapTopArtistFirstMet', { date: formatIsoDateShort(lang, artist.first_played_at) })}
      </div>
      {artist.top_track_urn && artist.top_track_title && (
        <button
          type="button"
          className="rc-jump-btn"
          onClick={(e) => {
            e.stopPropagation();
            onPreview({
              urn: artist.top_track_urn!,
              title: artist.top_track_title,
              artistName: artist.name,
              artworkUrl: artist.top_track_artwork_url ?? artist.avatar_url ?? null,
              startMs: artist.top_track_highlight?.start_ms ?? 0,
              lengthMs: artist.top_track_highlight?.length_ms ?? 20_000,
            });
          }}
        >
          <PlayIcon size={14} />
          <span>{artist.top_track_title}</span>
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
  const artists = data.top_artists.slice(0, 5);
  if (artists.length < 2) return null;

  return (
    <div className="rc-act rc-act--top-list" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapTopArtistsTitle')}</div>
      <div className="rc-top-list">
        {artists.map((ar, idx) => {
          const route = ar.canonical_id
            ? `/artist/${encodeURIComponent(ar.canonical_id)}`
            : ar.artist_urn
              ? `/user/${encodeURIComponent(ar.artist_urn)}`
              : null;
          return (
            <div
              key={ar.artist_key}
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
                src={imageProxyUrl(ar.avatar_url ?? null, 't200x200')}
                alt={ar.name}
                size={42}
              />
              <div className="rc-top-row__copy">
                <div className="rc-top-row__name">{ar.name}</div>
                <div className="rc-top-row__sub">
                  {t('recapPlaysCount', { formatted: formatCount(ar.plays) })} ·{' '}
                  {t('recapTopArtistTracks', { count: ar.unique_tracks })}
                </div>
              </div>
              {ar.top_listener_pct != null && (
                <span className="rc-pct-chip">
                  {t('recapTopPctShort', { pct: formatTopPct(ar.top_listener_pct) })}
                </span>
              )}
              {ar.top_track_urn && (
                <button
                  type="button"
                  className="rc-top-row__play"
                  aria-label={t('recapPreview')}
                  onClick={(e) => {
                    e.stopPropagation();
                    onPreview({
                      urn: ar.top_track_urn!,
                      title: ar.top_track_title ?? ar.name,
                      artistName: ar.name,
                      artworkUrl: ar.top_track_artwork_url ?? ar.avatar_url ?? null,
                      startMs: ar.top_track_highlight?.start_ms ?? 0,
                      lengthMs: ar.top_track_highlight?.length_ms ?? 20_000,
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
