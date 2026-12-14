import { memo } from 'react';
import { rpc } from '../../core';
import type { RecapData } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { navigate } from '../../router';
import {
  Avatar,
  FilmIcon,
  formatCount,
  GlobeIcon,
  HeartIcon,
  imageProxyUrl,
  MusicNoteIcon,
  PlayIcon,
  SafeImg,
  StarIcon,
} from '../../ui';
import { RecapTrackChip } from '../RecapTrackChip';
import { badgeLabelKey, formatIsoDateShort, formatMsClock, formatTopPct } from '../types';
import type { PreviewTarget } from '../useRecapAudio';

export const RecapChartsTab = memo(function RecapChartsTab({
  data,
  onPreview,
}: {
  data: RecapData;
  onPreview: (target: PreviewTarget) => void;
}) {
  const t = useT();
  const lang = useLang();

  const playFullTrack = (urn: string) => {
    void rpc('ui.recap_play_track', { urn }).catch(() => {});
  };

  return (
    <div className="rc-charts" data-ui="recap-charts-tab">
      <div className="rc-charts-grid">
        <section className="rc-panel">
          <div className="rc-panel__head">
            <span>{t('recapTopTracksTabTitle', { count: data.topTracks.length })}</span>
          </div>
          <div className="rc-chart-list">
            {data.topTracks.map((tr, i) => {
              const art = imageProxyUrl(tr.artworkUrl ?? null, 't200x200');
              return (
                <div key={tr.urn} className="rc-chart-row">
                  <span className="rc-chart-row__rank">{String(i + 1).padStart(2, '0')}</span>
                  <button
                    type="button"
                    className="rc-chart-row__art"
                    onClick={() =>
                      onPreview({
                        urn: tr.urn,
                        title: tr.title,
                        artistName: tr.artistName,
                        artworkUrl: tr.artworkUrl ?? null,
                        startMs: tr.highlight?.startMs ?? 0,
                        lengthMs: tr.highlight?.lengthMs ?? 20_000,
                        durationMs: tr.durationMs,
                      })
                    }
                  >
                    {art ? (
                      <SafeImg src={art} alt="" decoding="async" />
                    ) : (
                      <MusicNoteIcon size={15} />
                    )}
                    <span className="rc-chart-row__art-hover">
                      <PlayIcon size={13} />
                    </span>
                  </button>
                  <div
                    className="rc-chart-row__copy"
                    onClick={() => navigate(`/track/${encodeURIComponent(tr.urn)}`)}
                    role="button"
                    tabIndex={0}
                    onKeyDown={(e) => {
                      if (e.key === 'Enter' || e.key === ' ') {
                        e.preventDefault();
                        navigate(`/track/${encodeURIComponent(tr.urn)}`);
                      }
                    }}
                  >
                    <div className="rc-chart-row__title">
                      <span>{tr.title}</span>
                      {tr.hasVideo && <FilmIcon size={12} />}
                      {tr.isSuperliked ? (
                        <StarIcon size={12} filled />
                      ) : tr.isLiked ? (
                        <HeartIcon size={12} />
                      ) : null}
                    </div>
                    <div className="rc-chart-row__sub">
                      {tr.artistName}
                      {tr.genre ? ` · ${tr.genre}` : ''} · {tr.avgCompletionPct}%
                    </div>
                    {tr.lyricLine && (
                      <div className="rc-chart-row__lyric">"{tr.lyricLine.text}"</div>
                    )}
                  </div>
                  <div className="rc-chart-row__right">
                    {tr.topListenerPct != null && (
                      <span className="rc-pct-chip">
                        {t('recapTopPctShort', { pct: formatTopPct(tr.topListenerPct) })}
                      </span>
                    )}
                    <span className="rc-mono-num">{formatCount(tr.plays)}</span>
                    <button
                      type="button"
                      className="rc-chart-row__open"
                      title={t('recapPlayTrack')}
                      onClick={() => playFullTrack(tr.urn)}
                    >
                      <PlayIcon size={12} />
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </section>

        <div className="rc-charts-side">
          <section className="rc-panel">
            <div className="rc-panel__head">
              <span>{t('recapTopArtistsTabTitle', { count: data.topArtists.length })}</span>
            </div>
            <div className="rc-artist-list">
              {data.topArtists.map((ar, i) => {
                const route = ar.canonicalId
                  ? `/artist/${encodeURIComponent(ar.canonicalId)}`
                  : ar.artistUrn
                    ? `/user/${encodeURIComponent(ar.artistUrn)}`
                    : null;
                return (
                  <div key={ar.artistKey} className="rc-artist-row">
                    <span className="rc-chart-row__rank">{String(i + 1).padStart(2, '0')}</span>
                    <Avatar
                      src={imageProxyUrl(ar.avatarUrl ?? null, 't200x200')}
                      alt={ar.name}
                      size={40}
                    />
                    <div
                      className="rc-artist-row__copy"
                      onClick={() => route && navigate(route)}
                      role={route ? 'button' : undefined}
                      tabIndex={route ? 0 : undefined}
                      onKeyDown={(e) => {
                        if (route && e.key === 'Enter') navigate(route);
                      }}
                    >
                      <div className="rc-artist-row__name">
                        <span>{ar.name}</span>
                        {ar.topListenerPct != null && (
                          <span className="rc-pct-chip">
                            {t('recapTopPctShort', { pct: formatTopPct(ar.topListenerPct) })}
                          </span>
                        )}
                        {ar.country && <span className="rc-country-tag">{ar.country}</span>}
                      </div>
                      <div className="rc-artist-row__bar">
                        <div
                          className="rc-artist-row__fill"
                          style={{ width: `${Math.min(100, Math.max(4, ar.shareOfPlaysPct))}%` }}
                        />
                      </div>
                      <div className="rc-artist-row__meta">
                        {formatCount(ar.plays)} ·{' '}
                        {t('recapTopArtistTracks', { count: ar.uniqueTracks })} ·{' '}
                        {t('recapTopArtistFirstMet', {
                          date: formatIsoDateShort(lang, ar.firstPlayedAt),
                        })}
                      </div>
                    </div>
                    {ar.topTrackUrn && (
                      <button
                        type="button"
                        className="rc-chart-row__open"
                        title={ar.topTrackTitle ?? t('recapPreview')}
                        onClick={() =>
                          onPreview({
                            urn: ar.topTrackUrn!,
                            title: ar.topTrackTitle ?? ar.name,
                            artistName: ar.name,
                            artworkUrl: ar.topTrackArtworkUrl ?? ar.avatarUrl ?? null,
                            startMs: ar.topTrackHighlight?.startMs ?? 0,
                            lengthMs: ar.topTrackHighlight?.lengthMs ?? 20_000,
                          })
                        }
                      >
                        <PlayIcon size={12} />
                      </button>
                    )}
                  </div>
                );
              })}
            </div>
          </section>

          {(data.insights.repeatStreak ||
            data.insights.dropTrap ||
            data.insights.superlikeAnthem ||
            data.insights.secretObsession ||
            data.insights.untouchableTrack ||
            data.insights.loveAtFirstPlay) && (
            <section className="rc-panel">
              <div className="rc-panel__head">
                <span>{t('recapArtifactsTitle')}</span>
              </div>
              <div className="rc-stack-sm">
                {data.insights.repeatStreak && (
                  <RecapTrackChip
                    urn={data.insights.repeatStreak.track.urn}
                    title={data.insights.repeatStreak.track.title}
                    artistName={data.insights.repeatStreak.track.artistName}
                    artworkUrl={data.insights.repeatStreak.track.artworkUrl}
                    durationMs={data.insights.repeatStreak.track.durationMs}
                    highlight={data.insights.repeatStreak.track.highlight}
                    meta={t('recapRepeatStreakSub', {
                      count: data.insights.repeatStreak.count,
                      date: formatIsoDateShort(lang, data.insights.repeatStreak.date),
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.dropTrap && (
                  <RecapTrackChip
                    urn={data.insights.dropTrap.track.urn}
                    title={data.insights.dropTrap.track.title}
                    artistName={data.insights.dropTrap.track.artistName}
                    artworkUrl={data.insights.dropTrap.track.artworkUrl}
                    durationMs={data.insights.dropTrap.track.durationMs}
                    highlight={{ startMs: data.insights.dropTrap.momentMs, lengthMs: 20_000 }}
                    meta={t('recapDropTrapSub', {
                      time: formatMsClock(data.insights.dropTrap.momentMs),
                      count: data.insights.dropTrap.rewindsCount,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.superlikeAnthem && (
                  <RecapTrackChip
                    urn={data.insights.superlikeAnthem.track.urn}
                    title={data.insights.superlikeAnthem.track.title}
                    artistName={data.insights.superlikeAnthem.track.artistName}
                    artworkUrl={data.insights.superlikeAnthem.track.artworkUrl}
                    durationMs={data.insights.superlikeAnthem.track.durationMs}
                    highlight={data.insights.superlikeAnthem.track.highlight}
                    meta={t('recapSuperlikeAnthemSub', {
                      plays: data.insights.superlikeAnthem.plays,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.secretObsession && (
                  <RecapTrackChip
                    urn={data.insights.secretObsession.track.urn}
                    title={data.insights.secretObsession.track.title}
                    artistName={data.insights.secretObsession.track.artistName}
                    artworkUrl={data.insights.secretObsession.track.artworkUrl}
                    durationMs={data.insights.secretObsession.track.durationMs}
                    highlight={data.insights.secretObsession.track.highlight}
                    meta={t('recapObsessionSecretSub', {
                      plays: data.insights.secretObsession.plays,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.untouchableTrack && (
                  <RecapTrackChip
                    urn={data.insights.untouchableTrack.track.urn}
                    title={data.insights.untouchableTrack.track.title}
                    artistName={data.insights.untouchableTrack.track.artistName}
                    artworkUrl={data.insights.untouchableTrack.track.artworkUrl}
                    durationMs={data.insights.untouchableTrack.track.durationMs}
                    highlight={data.insights.untouchableTrack.track.highlight}
                    meta={t('recapObsessionUntouchableSub', {
                      plays: data.insights.untouchableTrack.plays,
                      pct: data.insights.untouchableTrack.avgCompletionPct,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.loveAtFirstPlay && (
                  <RecapTrackChip
                    urn={data.insights.loveAtFirstPlay.track.urn}
                    title={data.insights.loveAtFirstPlay.track.title}
                    artistName={data.insights.loveAtFirstPlay.track.artistName}
                    artworkUrl={data.insights.loveAtFirstPlay.track.artworkUrl}
                    durationMs={data.insights.loveAtFirstPlay.track.durationMs}
                    highlight={data.insights.loveAtFirstPlay.track.highlight}
                    meta={t('recapObsessionLoveSec', {
                      sec: data.insights.loveAtFirstPlay.secondsToLike,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
              </div>
            </section>
          )}

          {data.insights.geography && (
            <section className="rc-panel">
              <div className="rc-panel__head">
                <span className="rc-panel__head-icon">
                  <GlobeIcon size={14} />
                  {t('recapCoordsEyebrow')}
                </span>
                <span className="rc-mono-num">
                  {t('recapCountries', { count: data.insights.geography.countriesCount })}
                </span>
              </div>
              <div className="rc-pill-row">
                {data.insights.geography.topCountries.map((c) => (
                  <span key={c.code} className="rc-pill">
                    <strong>{c.code}</strong> · {c.sharePct}%
                  </span>
                ))}
              </div>
            </section>
          )}

          {data.badges.length > 0 && (
            <section className="rc-panel">
              <div className="rc-panel__head">
                <span>{t('recapFinaleBadges')}</span>
              </div>
              <div className="rc-badges-strip">
                {data.badges.map((b) => (
                  <div key={b.id} className={`rc-badge rc-badge--${b.tier}`}>
                    <span className="rc-badge__name">{t(badgeLabelKey(b.id))}</span>
                    <span className="rc-badge__val">{b.value}</span>
                  </div>
                ))}
              </div>
            </section>
          )}
        </div>
      </div>
    </div>
  );
});
