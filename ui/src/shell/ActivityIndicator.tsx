import { memo, useRef, useState } from 'react';
import { useSlice } from '../core';
import type { ActivityItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { useSyncCopy, useSyncSnap } from '../sync';
import { ActivityIcon, Menu } from '../ui';
import { ActivityPopoverBody, formatItemValue } from './ActivityRows';
import './ActivityIndicator.css';

function pillSummary(
  items: readonly ActivityItem[],
  totalCount: number,
  t: ReturnType<typeof useT>,
  syncLabel: string | null,
): string {
  const lead = items.find((i) => i.kind !== 'room' && i.kind !== 'sleep');
  if (lead && lead.kind === 'bulk' && totalCount === 1 && lead.total) {
    return `${lead.done}/${lead.total}`;
  }
  if (lead && lead.kind === 'sync' && syncLabel) {
    return syncLabel;
  }
  const value = lead ? formatItemValue(lead, t) : undefined;
  return value ?? t('activityRunning', { count: totalCount });
}

export const ActivityIndicator = memo(function ActivityIndicator() {
  const t = useT();
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const view = useSlice('ui.activity', (s) => s);
  const syncSnap = useSyncSnap();
  const syncCopy = useSyncCopy(syncSnap);

  if (!view || view.total_count === 0) return null;

  const summary = pillSummary(
    view.items,
    view.total_count,
    t,
    syncSnap.hasStatus ? syncCopy.label : null,
  );

  const waiting = !view.has_error && view.items.some((item) => item.status === 'waiting');
  const pillClass = view.has_error
    ? 'sh-act-pill is-warn'
    : waiting
      ? 'sh-act-pill is-waiting'
      : 'sh-act-pill';

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        className={pillClass}
        data-ui="activity-indicator"
        aria-expanded={open}
        aria-label={t('activity')}
        title={t('activity')}
        onClick={() => setOpen((prev) => !prev)}
      >
        <span className="sh-act-pill__dot" aria-hidden="true" />
        <ActivityIcon size={13} />
        <span className="sh-act-pill__text">{summary}</span>
        {view.lead_pct !== null && (
          <span className="sh-act-pill__bar" aria-hidden="true">
            <span style={{ width: `${view.lead_pct}%` }} />
          </span>
        )}
      </button>

      <Menu
        open={open}
        anchorRef={btnRef}
        align="end"
        width={296}
        ariaLabel={t('activity')}
        onClose={() => setOpen(false)}
      >
        <ActivityPopoverBody items={view.items} onClose={() => setOpen(false)} />
      </Menu>
    </>
  );
});
