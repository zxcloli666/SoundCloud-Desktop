import { memo } from 'react';
import type { WaitLane } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ArrowDownToLineIcon, ListEndIcon, ZapIcon } from '../ui';
import { WaitClock } from './WaitClock';

export const WaitProgress = memo(function WaitProgress({
  lane,
  ahead,
  etaSeconds,
  waitAt,
  synced,
}: {
  lane: WaitLane | null;
  ahead: number | null;
  etaSeconds: number | null;
  waitAt: number;
  synced: number | null;
}) {
  const t = useT();
  const hasWait = lane != null && etaSeconds != null;
  if (!hasWait && synced == null) return null;

  const laneKind = lane === 'read' ? 'read' : 'queue';

  return (
    <span data-ui="sync-wait-progress" data-lane={laneKind} className="sw-progress">
      {hasWait && (
        <span
          data-lane={laneKind}
          title={t(laneKind === 'read' ? 'syncWaitLaneRead' : 'syncWaitLaneQueue')}
          className={laneKind === 'read' ? 'sw-progress__lane is-read' : 'sw-progress__lane'}
        >
          {laneKind === 'read' ? <ZapIcon size={13} /> : <ListEndIcon size={13} />}
          {ahead != null && ahead > 0 && (
            <span className="sw-mono">{t('syncWaitAhead', { count: ahead })}</span>
          )}
          <WaitClock until={waitAt + etaSeconds * 1000} className="sw-mono sw-progress__eta" />
        </span>
      )}
      {synced != null && (
        <span title={t('syncWaitSaved')} className="sw-progress__saved">
          <ArrowDownToLineIcon size={13} />
          <span key={synced} className="sync-wait-fade sw-mono">
            {synced.toLocaleString()}
          </span>
        </span>
      )}
    </span>
  );
});
