import { memo, useRef, useState } from 'react';
import { useSlice } from '../core';
import type { ActivityItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ActivityIcon, Menu } from '../ui';
import { ActivityPopoverBody, formatItemValue } from './ActivityRows';
import './ActivityIndicator.css';

function pillSummary(
  items: readonly ActivityItem[],
  totalCount: number,
  t: ReturnType<typeof useT>,
): string {
  const lead = items.find((i) => i.kind !== 'room' && i.kind !== 'sleep');
  if (lead && lead.kind === 'bulk' && totalCount === 1 && lead.total) {
    return `${lead.done}/${lead.total}`;
  }
  const value = lead ? formatItemValue(lead, t) : undefined;
  return value ?? t('activityRunning', { count: totalCount });
}

export const ActivityIndicator = memo(function ActivityIndicator() {
  const t = useT();
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const view = useSlice('ui.activity', (s) => s);

  if (!view || view.totalCount === 0) return null;

  const summary = pillSummary(view.items, view.totalCount, t);

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        className={view.hasError ? 'sh-act-pill is-warn' : 'sh-act-pill'}
        data-ui="activity-indicator"
        aria-expanded={open}
        aria-label={t('activity')}
        title={t('activity')}
        onClick={() => setOpen((prev) => !prev)}
      >
        <span className="sh-act-pill__dot" aria-hidden="true" />
        <ActivityIcon size={13} />
        <span className="sh-act-pill__text">{summary}</span>
        {view.leadPct !== null && (
          <span className="sh-act-pill__bar" aria-hidden="true">
            <span style={{ width: `${view.leadPct}%` }} />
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
