import { memo } from 'react';
import type { RecapData } from '../../../core/gen/rpc';
import { useLang, useT } from '../../../i18n';
import { navigate } from '../../../router';
import {
  CrownIcon,
  formatCount,
  imageProxyUrl,
  MusicNoteIcon,
  PlayIcon,
  SafeImg,
} from '../../../ui';
import { formatIsoDateShort, formatTopPct } from '../../types';
import type { PreviewTarget } from '../../useRecapAudio';

export const ActTopTrack = memo(function ActTopTrack({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();
  const track = data.top_tracks[0];
  if (!track) return null;
  const art = imageProxyUrl(track.artwork_url ?? null, 't500x500');
  const soleListener =
    data.insights.desktop_crown?.track.urn === track.urn &&
    data.insights.desktop_crown.is_sole_listener;

  return (
    <div className="rc-act rc-act--top-track">
      <div className="rc-eyebrow">{t('recapTopTrackEyebrow')}</div>
      <div className="rc-track-spot">
        <div className="rc-track-spot__cover">
          {art ? (
            <SafeImg src={art} alt={track.title} decoding="async" />
          ) : (
            <MusicNoteIcon size={36} />
          )}
          <button
            type="button"
            className="rc-track-spot__play"
            aria-label={t('recapPreview')}
            onClick={(e) => {
              e.stopPropagation();
              onPreview({
                urn: track.urn,
                title: track.title,
                artistName: track.artist_name,
                artworkUrl: track.artwork_url ?? null,
                startMs: track.highlight?.start_ms ?? 0,
                lengthMs: track.highlight?.length_ms ?? 20_000,
                durationMs: track.duration_ms,
              });
            }}
          >
            <PlayIcon size={20} />
          </button>
        </div>
        <div className="rc-track-spot__info">
          <div className="rc-track-spot__rank">#01</div>
          <button
            type="button"
            className="rc-title-btn rc-title-btn--left"
            onClick={(e) => {
              e.stopPropagation();
              navigate(`/track/${encodeURIComponent(track.urn)}`);
            }}
          >
            {track.title}
          </button>
          <div className="rc-track-spot__artist">{track.artist_name}</div>
          {track.top_listener_pct != null ? (
            <div className="rc-rank-banner rc-rank-banner--left">
              <CrownIcon size={14} />
              <span>
                {t('recapTopListenerBadge', { pct: formatTopPct(track.top_listener_pct) })}
              </span>
            </div>
          ) : soleListener ? (
            <div className="rc-rank-banner rc-rank-banner--left">
              <CrownIcon size={14} />
              <span>{t('recapCrownSole')}</span>
            </div>
          ) : null}
          <div className="rc-pill-row rc-pill-row--left">
            <span className="rc-pill is-accent">
              {t('recapPlaysCount', { formatted: formatCount(track.plays) })}
            </span>
            {track.peak_day && track.peak_day_plays >= 3 && (
              <span className="rc-pill">
                {t('recapTopTrackPeakDay', {
                  date: formatIsoDateShort(lang, track.peak_day),
                  plays: track.peak_day_plays,
                })}
              </span>
            )}
          </div>
          <div className="rc-mono-foot">
            {t('recapTopTrackFirstMet', {
              date: formatIsoDateShort(lang, track.first_played_at),
            })}
          </div>
        </div>
      </div>
      {track.lyric_line && <blockquote className="rc-lyric">"{track.lyric_line.text}"</blockquote>}
    </div>
  );
});

export const ActTopTracks = memo(function ActTopTracks({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const tracks = data.top_tracks.slice(0, 5);
  if (tracks.length < 2) return null;

  return (
    <div className="rc-act rc-act--top-list" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapTopTracksTitle')}</div>
      <div className="rc-top-list">
        {tracks.map((tr, idx) => {
          const art = imageProxyUrl(tr.artwork_url ?? null, 't200x200');
          return (
            <div
              key={tr.urn}
              className={idx === 0 ? 'rc-top-row is-first' : 'rc-top-row'}
              role="button"
              tabIndex={0}
              onClick={() => navigate(`/track/${encodeURIComponent(tr.urn)}`)}
              onPointerDown={(e) => e.stopPropagation()}
              onKeyDown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  navigate(`/track/${encodeURIComponent(tr.urn)}`);
                }
              }}
            >
              <span className="rc-top-row__rank">0{idx + 1}</span>
              <div className="rc-top-row__art">
                {art ? <SafeImg src={art} alt="" decoding="async" /> : <MusicNoteIcon size={16} />}
              </div>
              <div className="rc-top-row__copy">
                <div className="rc-top-row__name">{tr.title}</div>
                <div className="rc-top-row__sub">{tr.artist_name}</div>
              </div>
              {tr.top_listener_pct != null && (
                <span className="rc-pct-chip">
                  {t('recapTopPctShort', { pct: formatTopPct(tr.top_listener_pct) })}
                </span>
              )}
              <span className="rc-top-row__count">{formatCount(tr.plays)}x</span>
              <button
                type="button"
                className="rc-top-row__play"
                aria-label={t('recapPreview')}
                onClick={(e) => {
                  e.stopPropagation();
                  onPreview({
                    urn: tr.urn,
                    title: tr.title,
                    artistName: tr.artist_name,
                    artworkUrl: tr.artwork_url ?? null,
                    startMs: tr.highlight?.start_ms ?? 0,
                    lengthMs: tr.highlight?.length_ms ?? 20_000,
                    durationMs: tr.duration_ms,
                  });
                }}
              >
                <PlayIcon size={12} />
              </button>
            </div>
          );
        })}
      </div>
    </div>
  );
});
