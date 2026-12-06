import { memo } from 'react';
import { useT } from '../i18n';
import { SettingsButton, SettingsRow } from '../settings/primitives';
import { SyncStatusBadge } from './SyncStatusChip';
import { useSyncCopy, useSyncSnap } from './syncCopy';

export const SyncStatusRow = memo(function SyncStatusRow() {
  const t = useT();
  const snap = useSyncSnap();
  const { hint, action } = useSyncCopy(snap);
  if (!snap.hasStatus) return null;

  return (
    <SettingsRow title={t('syncTitle')} desc={hint}>
      <div className="set-inline-row">
        <SyncStatusBadge snap={snap} withAction={false} />
        {action && (
          <SettingsButton label={action.label} disabled={action.disabled} onClick={action.run} />
        )}
      </div>
    </SettingsRow>
  );
});
