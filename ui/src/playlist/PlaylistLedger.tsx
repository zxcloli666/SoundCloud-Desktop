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
  if (!ledger || ledger.trackCount === 0) return null;

  const yearText =
    ledger.yearFrom && ledger.yearTo
      ? ledger.yearFrom === ledger.yearTo
        ? String(ledger.yearFrom)
        : t('plYearRange', { from: ledger.yearFrom, to: ledger.yearTo })
      : null;

  return (
    <div className="pl-ledger" data-ui="playlist-ledger">
      <Fact
        icon={<ListMusicIcon size={13} />}
        text={t('plTracksCount', { count: ledger.trackCount })}
      />
      {ledger.durationMs > 0 && (
        <Fact icon={<ClockIcon size={13} />} text={formatDurationLong(ledger.durationMs)} />
      )}
      {ledger.distinctArtists > 1 && (
        <Fact
          icon={<UserIcon size={13} />}
          text={t('plDistinctArtists', { count: ledger.distinctArtists })}
        />
      )}
      {ledger.distinctGenres > 1 && (
        <Fact
          icon={<HashIcon size={13} />}
          text={t('plSpansGenres', { count: ledger.distinctGenres })}
        />
      )}
      {yearText && <Fact icon={<CalendarIcon size={13} />} text={yearText} />}
    </div>
  );
});
