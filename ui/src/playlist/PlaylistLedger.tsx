import { memo, type ReactNode } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import {
  CalendarIcon,
  ClockIcon,
  formatDurationLong,
  HashIcon,
  ListMusicIcon,
  UserIcon,
} from '../ui';
import './PlaylistLedger.css';

function Fact({ icon, text }: { icon: ReactNode; text: string }) {
  return (
    <div className="pl-ledger__fact">
      <span className="pl-ledger__icon" aria-hidden="true">
        {icon}
      </span>
      <span className="pl-ledger__val">{text}</span>
    </div>
  );
}

export const PlaylistLedger = memo(function PlaylistLedger() {
  const t = useT();
  const ledger = useSlice('ui.playlist_ledger', (s) => s);
  if (!ledger || ledger.track_count === 0) return null;

  const yearText =
    ledger.year_from && ledger.year_to
      ? ledger.year_from === ledger.year_to
        ? String(ledger.year_from)
        : t('plYearRange', { from: ledger.year_from, to: ledger.year_to })
      : null;

  return (
    <div className="pl-ledger" data-ui="playlist-ledger">
      <Fact
        icon={<ListMusicIcon size={13} />}
        text={t('plTracksCount', { count: ledger.track_count })}
      />
      {ledger.duration_ms > 0 && (
        <Fact icon={<ClockIcon size={13} />} text={formatDurationLong(ledger.duration_ms)} />
      )}
      {ledger.distinct_artists > 1 && (
        <Fact
          icon={<UserIcon size={13} />}
          text={t('plDistinctArtists', { count: ledger.distinct_artists })}
        />
      )}
      {ledger.distinct_genres > 1 && (
        <Fact
          icon={<HashIcon size={13} />}
          text={t('plSpansGenres', { count: ledger.distinct_genres })}
        />
      )}
      {yearText && <Fact icon={<CalendarIcon size={13} />} text={yearText} />}
    </div>
  );
});
