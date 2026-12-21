import { memo, useCallback, useMemo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { StatsPeriod, StatsUnit, TimelineBar } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { ChartBarIcon, Empty, Segmented, Skeleton } from '../ui';
import { SyncNoticeCard } from './LibraryNotices';
import { DeltaChip, RhythmPanel, TopArtistsPanel, TopTracksPanel } from './StatsParts';
import './StatsView.css';

function formatHours(ms: number): string {
  const mins = Math.round(ms / 60_000);
  if (ms > 0 && mins === 0) return '<1m';
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  if (h > 0 && m > 0) return `${h}h ${m}m`;
  if (h > 0) return `${h}h`;
  return `${m}m`;
}

function capitalize(text: string): string {
  return text ? text.charAt(0).toUpperCase() + text.slice(1) : text;
}

function parseBarDate(key: string): Date | null {
  const parts = key.split('-').map(Number);
  const year = parts[0];
  const month = parts[1];
  if (!year || !month) return null;
  return new Date(year, month - 1, parts[2] || 1);
}

function axisIndexes(count: number): Set<number> {
  if (count <= 7) return new Set(Array.from({ length: count }, (_, i) => i));
  const ticks = Math.min(6, count);
  const picks = new Set<number>();
  for (let i = 0; i < ticks; i++) {
    picks.add(Math.round((i * (count - 1)) / (ticks - 1)));
  }
  return picks;
}

const ActivityChart = memo(function ActivityChart({
  bars,
  unit,
}: {
  bars: ReadonlyArray<TimelineBar>;
  unit: StatsUnit;
}) {
  const t = useT();
  const lang = useLang();
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);

  const maxBar = useMemo(() => Math.max(1, ...bars.map((b) => b.plays)), [bars]);
  const axis = useMemo(() => axisIndexes(bars.length), [bars.length]);

  const fmt = useMemo(
    () => ({
      dayFull: new Intl.DateTimeFormat(lang, { weekday: 'short', day: 'numeric', month: 'short' }),
      dayTick: new Intl.DateTimeFormat(lang, { day: 'numeric', month: 'short' }),
      weekday: new Intl.DateTimeFormat(lang, { weekday: 'short' }),
      monthFull: new Intl.DateTimeFormat(lang, { month: 'long', year: 'numeric' }),
      monthTick: new Intl.DateTimeFormat(lang, { month: 'short' }),
    }),
    [lang],
  );

  const formatTipDate = useCallback(
    (key: string) => {
      const date = parseBarDate(key);
      if (!date) return key;
      const raw = unit === 'month' ? fmt.monthFull.format(date) : fmt.dayFull.format(date);
      return capitalize(raw);
    },
    [fmt, unit],
  );

  const formatAxisDate = useCallback(
    (key: string) => {
      const date = parseBarDate(key);
      if (!date) return key;
      if (unit === 'month') return fmt.monthTick.format(date);
      return bars.length <= 7 ? capitalize(fmt.weekday.format(date)) : fmt.dayTick.format(date);
    },
    [bars.length, fmt, unit],
  );

  const hovered = hoverIdx != null ? (bars[hoverIdx] ?? null) : null;
  const hoverPct = hoverIdx != null && bars.length > 0 ? ((hoverIdx + 0.5) / bars.length) * 100 : 0;
  const hoverHeight = hovered ? (hovered.plays > 0 ? 12 + (hovered.plays / maxBar) * 88 : 4) : 0;

  return (
    <div className="lib-chart-wrap" onMouseLeave={() => setHoverIdx(null)}>
      <div
        className={hoverIdx != null ? 'lib-chart has-hover' : 'lib-chart'}
        aria-label={t('libStatsActivity')}
      >
        {bars.map((bar, idx) => {
          const ratio = bar.plays / maxBar;
          const active = hoverIdx === idx;
          return (
            <div
              key={bar.key}
              className={active ? 'lib-chart__col is-active' : 'lib-chart__col'}
              onMouseEnter={() => setHoverIdx(idx)}
            >
              <span
                className={bar.plays > 0 ? 'lib-chart__bar' : 'lib-chart__bar is-zero'}
                style={{
                  height: bar.plays > 0 ? `${12 + ratio * 88}%` : '4%',
                  opacity: active ? 1 : bar.plays > 0 ? 0.38 + ratio * 0.62 : 0.14,
                }}
              />
            </div>
          );
        })}

        {hovered && (
          <div
            role="tooltip"
            className="lib-tip"
            style={{
              left: `${hoverPct}%`,
              bottom: `calc(${hoverHeight}% + 10px)`,
              transform: `translateX(${-hoverPct}%)`,
            }}
          >
            <span className="lib-tip__head">{formatTipDate(hovered.key)}</span>
            <span className="lib-tip__row">
              <span
                className={hovered.plays > 0 ? 'lib-tip__dot' : 'lib-tip__dot is-zero'}
                aria-hidden="true"
              />
              <strong className="lib-tip__val">
                {t('libStatsPlaysCount', { count: hovered.plays.toLocaleString(lang) })}
              </strong>
              {hovered.listened_ms > 0 && (
                <span className="lib-tip__sub">· {formatHours(hovered.listened_ms)}</span>
              )}
            </span>
          </div>
        )}
      </div>

      <div className="lib-chart__axis" aria-hidden="true">
        {bars.map((bar, idx) => {
          const edge = idx === 0 ? ' is-start' : idx === bars.length - 1 ? ' is-end' : '';
          return (
            <span
              key={bar.key}
              className={`lib-chart__tick${edge}${hoverIdx === idx ? ' is-active' : ''}`}
            >
              {axis.has(idx) ? formatAxisDate(bar.key) : ''}
            </span>
          );
        })}
      </div>
    </div>
  );
});

export const StatsView = memo(function StatsView() {
  const t = useT();
  const stats = useSlice('ui.library_collection', (c) => c?.stats ?? null);
  const period = useSlice('ui.library_collection', (c) => c?.stats_period ?? 'month');
  const placeholder = useSlice('ui.library_collection', (c) => c?.stats_placeholder ?? false);
  const loading = useSlice('ui.library_collection', (c) => c?.loading ?? false);
  const notice = useSlice('ui.library_collection', (c) => c?.notice ?? null);

  const options = useMemo(
    () => [
      { value: 'week' as StatsPeriod, label: t('libStatsPeriodWeek') },
      { value: 'month' as StatsPeriod, label: t('libStatsPeriodMonth') },
      { value: 'year' as StatsPeriod, label: t('libStatsPeriodYear') },
      { value: 'all' as StatsPeriod, label: t('libStatsPeriodAll') },
    ],
    [t],
  );

  const onPeriod = useCallback((next: StatsPeriod) => {
    void rpc('ui.library_set_stats_period', { period: next }).catch(() => {});
  }, []);

  const onRetry = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'collection' }).catch(() => {});
  }, []);

  return (
    <div className="lib-stats">
      <div className="lib-stats__bar">
        <Segmented
          options={options}
          value={period}
          onChange={onPeriod}
          ariaLabel={t('libStatsTitle')}
        />
        {stats && (
          <span className="lib-stats__range">
            {stats.from} - {stats.to}
          </span>
        )}
      </div>

      {loading && !stats ? (
        <div className="lib-stats__skels">
          <Skeleton height={180} radius={22} />
          <Skeleton height={240} radius={22} />
        </div>
      ) : notice && !stats ? (
        <SyncNoticeCard notice={notice} onRetry={onRetry} />
      ) : !stats || stats.totals.plays === 0 ? (
        <Empty
          compact
          icon={<ChartBarIcon size={24} />}
          title={t('libStatsEmptyTitle')}
          hint={t('libStatsEmptyHint')}
        />
      ) : (
        <div className={placeholder ? 'lib-stats__body is-dim' : 'lib-stats__body'}>
          <section className="lib-spanel">
            <div className="lib-shero__top">
              <div>
                <p className="lib-shero__eyebrow">{t('libStatsListeningTime')}</p>
                <div className="lib-shero__big">
                  <span>{formatHours(stats.totals.listened_ms)}</span>
                  <DeltaChip value={stats.delta.listened_ms} />
                </div>
              </div>
              <div className="lib-shero__tiles">
                <div className="lib-shero__tile">
                  <span className="lib-shero__label">{t('libStatsPlays')}</span>
                  <strong className="lib-shero__val">{stats.totals.plays.toLocaleString()}</strong>
                  <DeltaChip value={stats.delta.plays} />
                </div>
                <div className="lib-shero__tile">
                  <span className="lib-shero__label">{t('libStatsTracks')}</span>
                  <strong className="lib-shero__val">{stats.totals.tracks.toLocaleString()}</strong>
                  <DeltaChip value={stats.delta.tracks} />
                </div>
                <div className="lib-shero__tile">
                  <span className="lib-shero__label">{t('libStatsArtists')}</span>
                  <strong className="lib-shero__val">
                    {stats.totals.artists.toLocaleString()}
                  </strong>
                  <DeltaChip value={stats.delta.artists} />
                </div>
              </div>
            </div>

            {stats.bars.length > 0 && <ActivityChart bars={stats.bars} unit={stats.unit} />}
          </section>

          <div className="lib-stats__two">
            <TopArtistsPanel artists={stats.top_artists} />
            <TopTracksPanel tracks={stats.top_tracks} />
          </div>

          <RhythmPanel rhythm={stats.rhythm} />
          <p className="lib-stats__note">{t('libStatsApprox')}</p>
        </div>
      )}
    </div>
  );
});
