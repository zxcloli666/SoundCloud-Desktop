import { memo } from 'react';
import type { LibraryStatsTeaser } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Link } from '../router';
import { ChartBarIcon, ChevronRightIcon, DislikeIcon, SparklesIcon } from '../ui';
import './LibraryTeasers.css';

function formatHours(ms: number): string {
  const mins = Math.round(ms / 60_000);
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  if (h > 0 && m > 0) return `${h}h ${m}m`;
  if (h > 0) return `${h}h`;
  return `${m}m`;
}

export const StatsTeaserCard = memo(function StatsTeaserCard({
  stats,
}: {
  stats: LibraryStatsTeaser;
}) {
  const t = useT();
  const max = Math.max(1, ...stats.bars);

  return (
    <Link to="/library/stats" className="lib-teaser">
      <span className="lib-teaser__ico" aria-hidden="true">
        <ChartBarIcon size={20} />
      </span>
      <div className="lib-teaser__body">
        <p className="lib-teaser__title">{t('libStatsTeaser')}</p>
        <p className="lib-teaser__sub">
          {t('libStatsPlaysCount', { count: stats.plays.toLocaleString() })}
          {' · '}
          {formatHours(stats.listened_ms)}
          {stats.top_artist ? ` · ${t('libStatsTopArtist', { name: stats.top_artist })}` : ''}
        </p>
      </div>
      {stats.bars.length > 0 && (
        <div className="lib-teaser__bars" aria-hidden="true">
          {stats.bars.slice(-30).map((plays, idx) => {
            const ratio = plays / max;
            return (
              <span
                key={idx}
                className="lib-teaser__bar"
                style={{
                  height: plays > 0 ? `${14 + ratio * 86}%` : '6%',
                  opacity: plays > 0 ? 0.25 + ratio * 0.6 : 0.1,
                }}
              />
            );
          })}
        </div>
      )}
      <span className="lib-teaser__chev" aria-hidden="true">
        <ChevronRightIcon size={18} />
      </span>
    </Link>
  );
});

export const RecapTeaserCard = memo(function RecapTeaserCard({ year }: { year: number }) {
  const t = useT();
  return (
    <Link to="/recap" className="lib-teaser lib-teaser--recap">
      <span className="lib-teaser__ico lib-teaser__ico--accent" aria-hidden="true">
        <SparklesIcon size={20} />
      </span>
      <div className="lib-teaser__body">
        <p className="lib-teaser__title">{t('libRecapTitle', { year })}</p>
        <p className="lib-teaser__sub">{t('libRecapSub')}</p>
      </div>
      <span className="lib-teaser__chev" aria-hidden="true">
        <ChevronRightIcon size={18} />
      </span>
    </Link>
  );
});

export const DislikesBanner = memo(function DislikesBanner({ count }: { count: number }) {
  const t = useT();
  if (count <= 0) return null;
  return (
    <Link to="/library/dislikes" className="lib-teaser">
      <span className="lib-teaser__ico" aria-hidden="true">
        <DislikeIcon size={18} />
      </span>
      <div className="lib-teaser__body">
        <p className="lib-teaser__title">{t('libDislikesTitle')}</p>
        <p className="lib-teaser__sub">{t('libDislikesSummary', { count })}</p>
      </div>
      <span className="lib-teaser__chev" aria-hidden="true">
        <ChevronRightIcon size={18} />
      </span>
    </Link>
  );
});
