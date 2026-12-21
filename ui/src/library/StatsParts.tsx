import { memo, useCallback, useMemo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ListenerKind, Rhythm, TopArtist, TopTrack } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import {
  Avatar,
  CrownIcon,
  imageProxyUrl,
  MoonIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
  SunIcon,
  SunriseIcon,
  SunsetIcon,
} from '../ui';
import { RowLikeLeaf } from './RowLikeLeaf';
import './StatsParts.css';

const ARCHETYPE_KEY: Record<ListenerKind, MessageKey> = {
  night: 'libStatsArchetypeNight',
  morning: 'libStatsArchetypeMorning',
  day: 'libStatsArchetypeDay',
  evening: 'libStatsArchetypeEvening',
};

const HOUR_TICKS = new Set([0, 6, 12, 18, 23]);

function capitalize(text: string): string {
  return text ? text.charAt(0).toUpperCase() + text.slice(1) : text;
}

function formatHour(hour: number): string {
  return `${String(hour % 24).padStart(2, '0')}:00`;
}

function weekdayLabels(lang: string): { short: string[]; long: string[] } {
  const shortFmt = new Intl.DateTimeFormat(lang, { weekday: 'short' });
  const longFmt = new Intl.DateTimeFormat(lang, { weekday: 'long' });
  const short: string[] = [];
  const long: string[] = [];
  for (let i = 0; i < 7; i++) {
    const date = new Date(2024, 0, 1 + i);
    short.push(capitalize(shortFmt.format(date)));
    long.push(capitalize(longFmt.format(date)));
  }
  return { short, long };
}

export const DeltaChip = memo(function DeltaChip({ value }: { value?: number | null }) {
  if (value == null) return null;
  const pos = value >= 0;
  const text = `${pos ? '+' : ''}${value}%`;
  return <span className={pos ? 'lib-delta is-pos' : 'lib-delta'}>{text}</span>;
});

export const TopArtistsPanel = memo(function TopArtistsPanel({
  artists,
}: {
  artists: ReadonlyArray<TopArtist>;
}) {
  const t = useT();
  if (artists.length === 0) return null;
  const max = Math.max(1, artists[0]?.plays ?? 1);
  const [lead, ...rest] = artists;

  return (
    <section className="lib-spanel">
      <h3 className="lib-spanel__title">{t('libStatsTopArtists')}</h3>
      {lead && (
        <button
          type="button"
          onClick={() =>
            lead.artist_urn && navigate(`/user/${encodeURIComponent(lead.artist_urn)}`)
          }
          className="lib-top-lead"
        >
          <span className="lib-top-lead__crown" aria-hidden="true">
            <CrownIcon size={14} />
          </span>
          <Avatar src={lead.artwork_url} alt={lead.artist_name} size={48} />
          <div className="lib-top-lead__body">
            <span className="lib-top-lead__name">{lead.artist_name}</span>
            <span className="lib-top-lead__sub">
              {t('libStatsPlaysCount', { count: lead.plays.toLocaleString() })}
            </span>
          </div>
        </button>
      )}
      <div className="lib-rank-list">
        {rest.slice(0, 7).map((item, idx) => (
          <button
            key={`${item.artist_name}:${idx}`}
            type="button"
            onClick={() =>
              item.artist_urn && navigate(`/user/${encodeURIComponent(item.artist_urn)}`)
            }
            className="lib-rank-row"
          >
            <span className="lib-rank-row__num">{idx + 2}</span>
            <div className="lib-rank-row__mid">
              <span className="lib-rank-row__name">{item.artist_name}</span>
              <span className="lib-rank-row__bar">
                <span
                  className="lib-rank-row__fill"
                  style={{ width: `${(item.plays / max) * 100}%` }}
                />
              </span>
            </div>
            <span className="lib-rank-row__val">{item.plays.toLocaleString()}</span>
          </button>
        ))}
      </div>
    </section>
  );
});

const TopTrackItem = memo(function TopTrackItem({
  item,
  index,
  max,
}: {
  item: TopTrack;
  index: number;
  max: number;
}) {
  const t = useT();
  const active = useSlice('player.now', (n) => n?.track === item.track_urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.track_urn));
  const primaryArtistId = useSlice(
    `track:${item.track_urn}`,
    (tr) => tr?.enrichment?.primary_artist?.id?.trim() || null,
  );
  const artistRoute = primaryArtistId
    ? `/artist/${encodeURIComponent(primaryArtistId)}`
    : item.artist_urn
      ? `/user/${encodeURIComponent(item.artist_urn)}`
      : null;
  const cover = imageProxyUrl(item.artwork_url, 't200x200');

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', { source: 'stats_top', urn: item.track_urn }).catch(() => {});
  }, [item.track_urn]);

  return (
    <div
      data-ui="track-row"
      className={active ? 'lib-strack is-active' : 'lib-strack'}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.track_urn, surface: 'library' })}
    >
      <span className="lib-rank-row__num">{index + 1}</span>
      <button
        type="button"
        onClick={onPlay}
        data-ui="artwork"
        aria-label={playing ? t('pause') : t('play')}
        className="lib-strack__art"
      >
        <SafeImg
          src={cover}
          alt=""
          decoding="async"
          className="lib-strack__img"
          fallback={
            <span className="lib-strack__fb" aria-hidden="true">
              <MusicNoteIcon size={13} />
            </span>
          }
        />
        <span data-scheme="dark" className={playing ? 'lib-hrow__ov is-playing' : 'lib-hrow__ov'}>
          {playing ? <PauseIcon size={12} /> : <PlayIcon size={12} />}
        </span>
      </button>
      <div className="lib-strack__mid">
        <button
          type="button"
          data-ui="track-title"
          onClick={() => navigate(`/track/${encodeURIComponent(item.track_urn)}`)}
          className="lib-strack__title"
        >
          {item.title}
        </button>
        <button
          type="button"
          data-ui="artist-name"
          onClick={() => artistRoute && navigate(artistRoute)}
          className="lib-strack__artist"
        >
          {item.artist_name}
        </button>
        <span className="lib-rank-row__bar">
          <span className="lib-rank-row__fill" style={{ width: `${(item.plays / max) * 100}%` }} />
        </span>
      </div>
      <RowLikeLeaf urn={item.track_urn} />
      <span className="lib-rank-row__val">{item.plays.toLocaleString()}</span>
    </div>
  );
});

export const TopTracksPanel = memo(function TopTracksPanel({
  tracks,
}: {
  tracks: ReadonlyArray<TopTrack>;
}) {
  const t = useT();
  const onPlayAll = useCallback(() => {
    void rpc('ui.library_play_all', { source: 'stats_top', shuffle: false }).catch(() => {});
  }, []);

  if (tracks.length === 0) return null;
  const max = Math.max(1, tracks[0]?.plays ?? 1);

  return (
    <section className="lib-spanel">
      <div className="lib-spanel__head">
        <h3 className="lib-spanel__title">{t('libStatsTopTracks')}</h3>
        <button type="button" onClick={onPlayAll} className="lib-fresh__play">
          <PlayIcon size={11} />
          <span>{t('homeReleasesPlayAll')}</span>
        </button>
      </div>
      <div className="lib-rank-list">
        {tracks.slice(0, 8).map((item, idx) => (
          <TopTrackItem key={item.track_urn} item={item} index={idx} max={max} />
        ))}
      </div>
    </section>
  );
});

export const RhythmPanel = memo(function RhythmPanel({ rhythm }: { rhythm: Rhythm }) {
  const t = useT();
  const lang = useLang();
  const [hover, setHover] = useState<{ wd: number; hr: number } | null>(null);
  const days = useMemo(() => weekdayLabels(lang), [lang]);

  const icon =
    rhythm.kind === 'night' ? (
      <MoonIcon size={15} />
    ) : rhythm.kind === 'morning' ? (
      <SunriseIcon size={15} />
    ) : rhythm.kind === 'day' ? (
      <SunIcon size={15} />
    ) : (
      <SunsetIcon size={15} />
    );

  const max = Math.max(1, rhythm.max);
  const hoverVal = hover ? (rhythm.grid[hover.wd]?.[hover.hr] ?? 0) : 0;
  const hoverShare =
    hover && hoverVal > 0 && rhythm.total > 0 ? Math.round((hoverVal / rhythm.total) * 100) : 0;
  const hoverPct = hover ? ((hover.hr + 0.5) / 24) * 100 : 0;

  return (
    <section className="lib-spanel">
      <div className="lib-rhythm__top">
        <h3 className="lib-spanel__title">{t('libStatsRhythm')}</h3>
        <div className="lib-rhythm__pills">
          <span className="lib-rhythm__pill">
            {icon}
            <span>
              {t(ARCHETYPE_KEY[rhythm.kind])} · {Math.round(rhythm.kind_share * 100)}%
            </span>
          </span>
          <span className="lib-rhythm__pill">
            {t('libStatsPeakHour')}: {formatHour(rhythm.peak_hour)}
          </span>
          <span className="lib-rhythm__pill">
            {t('libStatsPeakDay')}: {days.short[rhythm.peak_weekday] ?? ''}
          </span>
        </div>
      </div>

      <div className="lib-rhythm__grid">
        <div className="lib-rhythm__body">
          <div className="lib-rhythm__days" aria-hidden="true">
            {rhythm.grid.map((_, wd) => (
              <span
                key={wd}
                className={hover?.wd === wd ? 'lib-rhythm__day is-active' : 'lib-rhythm__day'}
              >
                {days.short[wd] ?? ''}
              </span>
            ))}
          </div>

          <div
            className={hover ? 'lib-rhythm__matrix has-hover' : 'lib-rhythm__matrix'}
            onMouseLeave={() => setHover(null)}
          >
            {rhythm.grid.map((row, wd) => (
              <div key={wd} className="lib-rhythm__cells">
                {row.map((val, hr) => {
                  const ratio = val / max;
                  const active = hover?.wd === wd && hover?.hr === hr;
                  const axis = hover != null && (hover.wd === wd || hover.hr === hr);
                  const cls = [
                    'lib-rhythm__cell',
                    val === 0 ? 'is-zero' : '',
                    active ? 'is-active' : axis ? 'is-axis' : '',
                  ]
                    .filter(Boolean)
                    .join(' ');
                  const pct = active ? 100 : Math.round((0.18 + ratio * 0.82) * 100);
                  return (
                    <span
                      key={hr}
                      className={cls}
                      onMouseEnter={() => setHover({ wd, hr })}
                      style={{
                        background:
                          val > 0
                            ? `color-mix(in srgb, var(--color-accent) ${pct}%, transparent)`
                            : `rgb(var(--ink) / ${active ? 0.24 : 0.06})`,
                      }}
                    />
                  );
                })}
              </div>
            ))}

            {hover && (
              <div
                role="tooltip"
                className="lib-tip"
                style={{
                  left: `${hoverPct}%`,
                  bottom: `calc(100% - ${hover.wd} * (var(--rhythm-cell-h) + var(--rhythm-gap)) + 10px)`,
                  transform: `translateX(${-hoverPct}%)`,
                }}
              >
                <span className="lib-tip__head">
                  {days.long[hover.wd] ?? ''}, {formatHour(hover.hr)}–{formatHour(hover.hr + 1)}
                </span>
                <span className="lib-tip__row">
                  <span
                    className={hoverVal > 0 ? 'lib-tip__dot' : 'lib-tip__dot is-zero'}
                    aria-hidden="true"
                  />
                  <strong className="lib-tip__val">
                    {t('libStatsPlaysCount', { count: hoverVal.toLocaleString(lang) })}
                  </strong>
                  {hoverShare >= 1 && <span className="lib-tip__sub">· {hoverShare}%</span>}
                </span>
              </div>
            )}
          </div>
        </div>

        <div className="lib-rhythm__hours" aria-hidden="true">
          {Array.from({ length: 24 }, (_, hr) => {
            const edge = hr === 0 ? ' is-start' : hr === 23 ? ' is-end' : '';
            const active = hover?.hr === hr ? ' is-active' : '';
            return (
              <span key={hr} className={`lib-rhythm__hour${edge}${active}`}>
                {HOUR_TICKS.has(hr) ? formatHour(hr) : ''}
              </span>
            );
          })}
        </div>
      </div>
    </section>
  );
});
