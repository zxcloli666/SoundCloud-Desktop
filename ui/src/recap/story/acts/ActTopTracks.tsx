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
  const track = data.topTracks[0];
  if (!track) return null;
  const art = imageProxyUrl(track.artworkUrl ?? null, 't500x500');
  const soleListener =
    data.insights.desktopCrown?.track.urn === track.urn &&
    data.insights.desktopCrown.isSoleListener;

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
                artistName: track.artistName,
                artworkUrl: track.artworkUrl ?? null,
                startMs: track.highlight?.startMs ?? 0,
                lengthMs: track.highlight?.lengthMs ?? 20_000,
                durationMs: track.durationMs,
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
          <div className="rc-track-spot__artist">{track.artistName}</div>
          {track.topListenerPct != null ? (
            <div className="rc-rank-banner rc-rank-banner--left">
              <CrownIcon size={14} />
              <span>{t('recapTopListenerBadge', { pct: formatTopPct(track.topListenerPct) })}</span>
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
            {track.peakDay && track.peakDayPlays >= 3 && (
              <span className="rc-pill">
                {t('recapTopTrackPeakDay', {
                  date: formatIsoDateShort(lang, track.peakDay),
                  plays: track.peakDayPlays,
                })}
              </span>
            )}
          </div>
          <div className="rc-mono-foot">
            {t('recapTopTrackFirstMet', {
              date: formatIsoDateShort(lang, track.firstPlayedAt),
            })}
          </div>
        </div>
      </div>
      {track.lyricLine && <blockquote className="rc-lyric">"{track.lyricLine.text}"</blockquote>}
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
  const tracks = data.topTracks.slice(0, 5);
  if (tracks.length < 2) return null;

  return (
    <div className="rc-act rc-act--top-list" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapTopTracksTitle')}</div>
      <div className="rc-top-list">
        {tracks.map((tr, idx) => {
          const art = imageProxyUrl(tr.artworkUrl ?? null, 't200x200');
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
                <div className="rc-top-row__sub">{tr.artistName}</div>
              </div>
              {tr.topListenerPct != null && (
                <span className="rc-pct-chip">
                  {t('recapTopPctShort', { pct: formatTopPct(tr.topListenerPct) })}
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
                    artistName: tr.artistName,
                    artworkUrl: tr.artworkUrl ?? null,
                    startMs: tr.highlight?.startMs ?? 0,
                    lengthMs: tr.highlight?.lengthMs ?? 20_000,
                    durationMs: tr.durationMs,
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
