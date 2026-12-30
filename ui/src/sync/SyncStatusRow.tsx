import { memo } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import { useT } from '../i18n';
import { SettingsButton, SettingsRow } from '../settings/primitives';
import { SyncBreakdownPills, SyncStatusBadge } from './SyncStatusChip';
import { useSyncCopy, useSyncSnap } from './syncCopy';

export const SyncStatusRow = memo(function SyncStatusRow() {
  const t = useT();
  const caps = useCapabilities();
  const snap = useSyncSnap();
  const mobileCanStart = useSlice('desktop.mobile_sync', (s) =>
    Boolean(s?.can_start || s?.phase === 'needs_consent'),
  );
  const { state, hint, items, action } = useSyncCopy(snap);
  if (!snap.hasStatus) return null;

  const canStartMobileSync = caps.mobile_sync && mobileCanStart && state !== 'relogin';

  if (state === 'synced') {
    return (
      <SettingsRow title={t('syncTitle')} desc={hint}>
        <div className="set-inline-row">
          <SyncStatusBadge snap={snap} withAction={false} />
        </div>
      </SettingsRow>
    );
  }

  const first = items[0];
  const showBreakdown = items.length > 1 || (first !== undefined && first.tone !== state);

  return (
    <div data-ui="settings-row" data-state={state} className="set-row sync-row">
      <div className="sync-row__top">
        <div className="set-row__title">
          <span>{t('syncTitle')}</span>
        </div>
        <div className="set-inline-row sync-row__ctrl">
          <SyncStatusBadge snap={snap} withAction={false} />
          {canStartMobileSync && (
            <SettingsButton
              label={t('syncMobileStart')}
              onClick={() => void rpc('mobile_sync.start').catch(() => {})}
            />
          )}
          {action && (
            <SettingsButton label={action.label} disabled={action.disabled} onClick={action.run} />
          )}
        </div>
      </div>
      <p className="sync-row__desc">{hint}</p>
      {showBreakdown && <SyncBreakdownPills items={items} />}
    </div>
  );
});
