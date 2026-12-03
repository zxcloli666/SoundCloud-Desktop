import { memo, useCallback, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type { StatsPeriod } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ChartBarIcon, Empty, Segmented, Skeleton } from '../ui';
import { SyncNoticeCard } from './LibraryNotices';
import { DeltaChip, RhythmPanel, TopArtistsPanel, TopTracksPanel } from './StatsParts';
import './StatsView.css';

function formatHours(ms: number): string {
  const mins = Math.round(ms / 60_000);
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  if (h > 0 && m > 0) return `${h}h ${m}m`;
  if (h > 0) return `${h}h`;
  return `${m}m`;
}

export const StatsView = memo(function StatsView() {
  const t = useT();
  const stats = useSlice('ui.library_collection', (c) => c?.stats ?? null);
  const period = useSlice('ui.library_collection', (c) => c?.statsPeriod ?? 'month');
  const placeholder = useSlice('ui.library_collection', (c) => c?.statsPlaceholder ?? false);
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

  const maxBar = useMemo(
    () => Math.max(1, ...(stats?.bars.map((b) => b.plays) ?? [1])),
    [stats?.bars],
  );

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
                  <span>{formatHours(stats.totals.listenedMs)}</span>
                  <DeltaChip value={stats.delta.listenedMs} />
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

            {stats.bars.length > 0 && (
              <div className="lib-chart" aria-label={t('libStatsActivity')}>
                {stats.bars.map((bar) => {
                  const ratio = bar.plays / maxBar;
                  return (
                    <span
                      key={bar.key}
                      title={`${bar.key}: ${bar.plays}`}
                      className="lib-chart__bar"
                      style={{
                        height: bar.plays > 0 ? `${12 + ratio * 88}%` : '4%',
                        opacity: bar.plays > 0 ? 0.35 + ratio * 0.65 : 0.12,
                      }}
                    />
                  );
                })}
              </div>
            )}
          </section>

          <div className="lib-stats__two">
            <TopArtistsPanel artists={stats.topArtists} />
            <TopTracksPanel tracks={stats.topTracks} />
          </div>

          <RhythmPanel rhythm={stats.rhythm} />
          <p className="lib-stats__note">{t('libStatsApprox')}</p>
        </div>
      )}
    </div>
  );
});
