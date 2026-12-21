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
            <span>{t('recapTopTracksTabTitle', { count: data.top_tracks.length })}</span>
          </div>
          <div className="rc-chart-list">
            {data.top_tracks.map((tr, i) => {
              const art = imageProxyUrl(tr.artwork_url ?? null, 't200x200');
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
                        artistName: tr.artist_name,
                        artworkUrl: tr.artwork_url ?? null,
                        startMs: tr.highlight?.start_ms ?? 0,
                        lengthMs: tr.highlight?.length_ms ?? 20_000,
                        durationMs: tr.duration_ms,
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
                      {tr.has_video && <FilmIcon size={12} />}
                      {tr.is_superliked ? (
                        <StarIcon size={12} filled />
                      ) : tr.is_liked ? (
                        <HeartIcon size={12} />
                      ) : null}
                    </div>
                    <div className="rc-chart-row__sub">
                      {tr.artist_name}
                      {tr.genre ? ` · ${tr.genre}` : ''} · {tr.avg_completion_pct}%
                    </div>
                    {tr.lyric_line && (
                      <div className="rc-chart-row__lyric">"{tr.lyric_line.text}"</div>
                    )}
                  </div>
                  <div className="rc-chart-row__right">
                    {tr.top_listener_pct != null && (
                      <span className="rc-pct-chip">
                        {t('recapTopPctShort', { pct: formatTopPct(tr.top_listener_pct) })}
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
              <span>{t('recapTopArtistsTabTitle', { count: data.top_artists.length })}</span>
            </div>
            <div className="rc-artist-list">
              {data.top_artists.map((ar, i) => {
                const route = ar.canonical_id
                  ? `/artist/${encodeURIComponent(ar.canonical_id)}`
                  : ar.artist_urn
                    ? `/user/${encodeURIComponent(ar.artist_urn)}`
                    : null;
                return (
                  <div key={ar.artist_key} className="rc-artist-row">
                    <span className="rc-chart-row__rank">{String(i + 1).padStart(2, '0')}</span>
                    <Avatar
                      src={imageProxyUrl(ar.avatar_url ?? null, 't200x200')}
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
                        {ar.top_listener_pct != null && (
                          <span className="rc-pct-chip">
                            {t('recapTopPctShort', { pct: formatTopPct(ar.top_listener_pct) })}
                          </span>
                        )}
                        {ar.country && <span className="rc-country-tag">{ar.country}</span>}
                      </div>
                      <div className="rc-artist-row__bar">
                        <div
                          className="rc-artist-row__fill"
                          style={{ width: `${Math.min(100, Math.max(4, ar.share_of_plays_pct))}%` }}
                        />
                      </div>
                      <div className="rc-artist-row__meta">
                        {formatCount(ar.plays)} ·{' '}
                        {t('recapTopArtistTracks', { count: ar.unique_tracks })} ·{' '}
                        {t('recapTopArtistFirstMet', {
                          date: formatIsoDateShort(lang, ar.first_played_at),
                        })}
                      </div>
                    </div>
                    {ar.top_track_urn && (
                      <button
                        type="button"
                        className="rc-chart-row__open"
                        title={ar.top_track_title ?? t('recapPreview')}
                        onClick={() =>
                          onPreview({
                            urn: ar.top_track_urn!,
                            title: ar.top_track_title ?? ar.name,
                            artistName: ar.name,
                            artworkUrl: ar.top_track_artwork_url ?? ar.avatar_url ?? null,
                            startMs: ar.top_track_highlight?.start_ms ?? 0,
                            lengthMs: ar.top_track_highlight?.length_ms ?? 20_000,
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

          {(data.insights.repeat_streak ||
            data.insights.drop_trap ||
            data.insights.superlike_anthem ||
            data.insights.secret_obsession ||
            data.insights.untouchable_track ||
            data.insights.love_at_first_play) && (
            <section className="rc-panel">
              <div className="rc-panel__head">
                <span>{t('recapArtifactsTitle')}</span>
              </div>
              <div className="rc-stack-sm">
                {data.insights.repeat_streak && (
                  <RecapTrackChip
                    urn={data.insights.repeat_streak.track.urn}
                    title={data.insights.repeat_streak.track.title}
                    artistName={data.insights.repeat_streak.track.artist_name}
                    artworkUrl={data.insights.repeat_streak.track.artwork_url}
                    durationMs={data.insights.repeat_streak.track.duration_ms}
                    highlight={data.insights.repeat_streak.track.highlight}
                    meta={t('recapRepeatStreakSub', {
                      count: data.insights.repeat_streak.count,
                      date: formatIsoDateShort(lang, data.insights.repeat_streak.date),
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.drop_trap && (
                  <RecapTrackChip
                    urn={data.insights.drop_trap.track.urn}
                    title={data.insights.drop_trap.track.title}
                    artistName={data.insights.drop_trap.track.artist_name}
                    artworkUrl={data.insights.drop_trap.track.artwork_url}
                    durationMs={data.insights.drop_trap.track.duration_ms}
                    highlight={{ start_ms: data.insights.drop_trap.moment_ms, length_ms: 20_000 }}
                    meta={t('recapDropTrapSub', {
                      time: formatMsClock(data.insights.drop_trap.moment_ms),
                      count: data.insights.drop_trap.rewinds_count,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.superlike_anthem && (
                  <RecapTrackChip
                    urn={data.insights.superlike_anthem.track.urn}
                    title={data.insights.superlike_anthem.track.title}
                    artistName={data.insights.superlike_anthem.track.artist_name}
                    artworkUrl={data.insights.superlike_anthem.track.artwork_url}
                    durationMs={data.insights.superlike_anthem.track.duration_ms}
                    highlight={data.insights.superlike_anthem.track.highlight}
                    meta={t('recapSuperlikeAnthemSub', {
                      plays: data.insights.superlike_anthem.plays,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.secret_obsession && (
                  <RecapTrackChip
                    urn={data.insights.secret_obsession.track.urn}
                    title={data.insights.secret_obsession.track.title}
                    artistName={data.insights.secret_obsession.track.artist_name}
                    artworkUrl={data.insights.secret_obsession.track.artwork_url}
                    durationMs={data.insights.secret_obsession.track.duration_ms}
                    highlight={data.insights.secret_obsession.track.highlight}
                    meta={t('recapObsessionSecretSub', {
                      plays: data.insights.secret_obsession.plays,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.untouchable_track && (
                  <RecapTrackChip
                    urn={data.insights.untouchable_track.track.urn}
                    title={data.insights.untouchable_track.track.title}
                    artistName={data.insights.untouchable_track.track.artist_name}
                    artworkUrl={data.insights.untouchable_track.track.artwork_url}
                    durationMs={data.insights.untouchable_track.track.duration_ms}
                    highlight={data.insights.untouchable_track.track.highlight}
                    meta={t('recapObsessionUntouchableSub', {
                      plays: data.insights.untouchable_track.plays,
                      pct: data.insights.untouchable_track.avg_completion_pct,
                    })}
                    onPreview={onPreview}
                    compact
                  />
                )}
                {data.insights.love_at_first_play && (
                  <RecapTrackChip
                    urn={data.insights.love_at_first_play.track.urn}
                    title={data.insights.love_at_first_play.track.title}
                    artistName={data.insights.love_at_first_play.track.artist_name}
                    artworkUrl={data.insights.love_at_first_play.track.artwork_url}
                    durationMs={data.insights.love_at_first_play.track.duration_ms}
                    highlight={data.insights.love_at_first_play.track.highlight}
                    meta={t('recapObsessionLoveSec', {
                      sec: data.insights.love_at_first_play.seconds_to_like,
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
                  {t('recapCountries', { count: data.insights.geography.countries_count })}
                </span>
              </div>
              <div className="rc-pill-row">
                {data.insights.geography.top_countries.map((c) => (
                  <span key={c.code} className="rc-pill">
                    <strong>{c.code}</strong> · {c.share_pct}%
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
