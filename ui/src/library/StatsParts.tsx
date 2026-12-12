import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { ListenerKind, Rhythm, TopArtist, TopTrack } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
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

const WEEKDAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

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
          onClick={() => lead.artistUrn && navigate(`/user/${encodeURIComponent(lead.artistUrn)}`)}
          className="lib-top-lead"
        >
          <span className="lib-top-lead__crown" aria-hidden="true">
            <CrownIcon size={14} />
          </span>
          <Avatar src={lead.artworkUrl} alt={lead.artistName} size={48} />
          <div className="lib-top-lead__body">
            <span className="lib-top-lead__name">{lead.artistName}</span>
            <span className="lib-top-lead__sub">
              {t('libStatsPlaysCount', { count: lead.plays.toLocaleString() })}
            </span>
          </div>
        </button>
      )}
      <div className="lib-rank-list">
        {rest.slice(0, 7).map((item, idx) => (
          <button
            key={`${item.artistName}:${idx}`}
            type="button"
            onClick={() =>
              item.artistUrn && navigate(`/user/${encodeURIComponent(item.artistUrn)}`)
            }
            className="lib-rank-row"
          >
            <span className="lib-rank-row__num">{idx + 2}</span>
            <div className="lib-rank-row__mid">
              <span className="lib-rank-row__name">{item.artistName}</span>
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
  const active = useSlice('player.now', (n) => n?.track === item.trackUrn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.trackUrn));
  const cover = imageProxyUrl(item.artworkUrl, 't200x200');

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', { source: 'statsTop', urn: item.trackUrn }).catch(() => {});
  }, [item.trackUrn]);

  return (
    <div
      data-ui="track-row"
      className={active ? 'lib-strack is-active' : 'lib-strack'}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.trackUrn, surface: 'library' })}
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
          onClick={() => navigate(`/track/${encodeURIComponent(item.trackUrn)}`)}
          className="lib-strack__title"
        >
          {item.title}
        </button>
        <button
          type="button"
          data-ui="artist-name"
          onClick={() => item.artistUrn && navigate(`/user/${encodeURIComponent(item.artistUrn)}`)}
          className="lib-strack__artist"
        >
          {item.artistName}
        </button>
        <span className="lib-rank-row__bar">
          <span className="lib-rank-row__fill" style={{ width: `${(item.plays / max) * 100}%` }} />
        </span>
      </div>
      <RowLikeLeaf urn={item.trackUrn} />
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
    void rpc('ui.library_play_all', { source: 'statsTop', shuffle: false }).catch(() => {});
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
          <TopTrackItem key={item.trackUrn} item={item} index={idx} max={max} />
        ))}
      </div>
    </section>
  );
});

export const RhythmPanel = memo(function RhythmPanel({ rhythm }: { rhythm: Rhythm }) {
  const t = useT();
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

  return (
    <section className="lib-spanel">
      <div className="lib-rhythm__top">
        <h3 className="lib-spanel__title">{t('libStatsRhythm')}</h3>
        <div className="lib-rhythm__pills">
          <span className="lib-rhythm__pill">
            {icon}
            <span>
              {t(ARCHETYPE_KEY[rhythm.kind])} · {Math.round(rhythm.kindShare * 100)}%
            </span>
          </span>
          <span className="lib-rhythm__pill">
            {t('libStatsPeakHour')}: {String(rhythm.peakHour).padStart(2, '0')}:00
          </span>
          <span className="lib-rhythm__pill">
            {t('libStatsPeakDay')}: {WEEKDAYS[rhythm.peakWeekday] ?? ''}
          </span>
        </div>
      </div>

      <div className="lib-rhythm__grid">
        {rhythm.grid.map((row, wd) => (
          <div key={wd} className="lib-rhythm__row">
            <span className="lib-rhythm__day">{WEEKDAYS[wd] ?? ''}</span>
            <div className="lib-rhythm__cells">
              {row.map((val, hr) => {
                const ratio = val / max;
                return (
                  <span
                    key={hr}
                    title={`${WEEKDAYS[wd] ?? ''} ${String(hr).padStart(2, '0')}:00 · ${val}`}
                    className="lib-rhythm__cell"
                    style={{
                      opacity: val > 0 ? 0.16 + ratio * 0.84 : 0.06,
                      background: val > 0 ? 'var(--color-accent)' : 'rgb(var(--ink))',
                    }}
                  />
                );
              })}
            </div>
          </div>
        ))}
      </div>
    </section>
  );
});
