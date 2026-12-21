import { memo } from 'react';
import { useSlice } from '../core';
import type { RoomSyncBadgeKind } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CheckIcon, LoaderIcon, WifiOffIcon } from '../ui';

function labelFor(kind: RoomSyncBadgeKind, count: number, t: ReturnType<typeof useT>): string {
  switch (kind) {
    case 'reconnecting':
      return t('tgSyncReconnecting');
    case 'waiting':
      return t(count === 1 ? 'tgSyncWaitingOne' : 'tgSyncWaitingOther', { count });
    case 'hosting':
      return t(count === 1 ? 'tgSyncHostingOne' : 'tgSyncHostingOther', { count });
    case 'alone':
      return t('tgSyncAlone');
    case 'host_away':
      return t('tgSyncHostAway');
    case 'catching_up':
      return t('tgSyncCatchingUp');
    case 'synced':
      return t('tgSyncSynced');
  }
}

export const SyncBadge = memo(function SyncBadge() {
  const t = useT();
  const visible = useSlice('ui.together_sync', (s) => s?.visible ?? false);
  const tone = useSlice('ui.together_sync', (s) => s?.tone ?? 'good');
  const kind = useSlice('ui.together_sync', (s) => s?.kind ?? 'synced');
  const count = useSlice('ui.together_sync', (s) => s?.count ?? 0);
  const driftText = useSlice('ui.together_sync', (s) => s?.drift_text ?? null);

  if (!visible) return null;

  const label = labelFor(kind, count, t);
  return (
    <div className="tg-sync" data-tone={tone} title={driftText ? `${label} (${driftText})` : label}>
      {tone === 'good' ? (
        <CheckIcon size={12} />
      ) : tone === 'busy' ? (
        <LoaderIcon size={12} className="tg-spin" />
      ) : (
        <WifiOffIcon size={12} />
      )}
      <span className="tg-sync__label">{label}</span>
      {driftText && <span className="tg-sync__drift">{driftText}</span>}
    </div>
  );
});
