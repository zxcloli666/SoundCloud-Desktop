import { rpc, useSlice } from '../core';
import type { SyncPhase, SyncView } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';

const HOUR_THRESHOLD_SEC = 90 * 60;

export type SyncAction = {
  label: string;
  run: () => void;
  disabled: boolean;
};

export type SyncCopy = {
  state: SyncPhase;
  label: string;
  hint: string;
  action?: SyncAction;
};

export function syncTimeText(
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
  sec: number | null | undefined,
): string {
  if (sec == null || sec < 60) return t('syncRetrySoon');
  if (sec < HOUR_THRESHOLD_SEC) return t('syncRetryMinutes', { count: Math.ceil(sec / 60) });
  return t('syncRetryHours', { count: Math.round(sec / 3600) });
}

export type SyncChipSnap = {
  hasStatus: boolean;
  phase: SyncPhase;
  cooling: boolean;
  pendingCount: number;
  failedOnly: number;
  delayedCount: number;
  deadCount: number;
  retryInSec: number | null;
};

export function sameSyncSnap(a: SyncChipSnap, b: SyncChipSnap): boolean {
  return (
    a.hasStatus === b.hasStatus &&
    a.phase === b.phase &&
    a.cooling === b.cooling &&
    a.pendingCount === b.pendingCount &&
    a.failedOnly === b.failedOnly &&
    a.delayedCount === b.delayedCount &&
    a.deadCount === b.deadCount &&
    a.retryInSec === b.retryInSec
  );
}

export function selectSyncSnap(view: SyncView | undefined): SyncChipSnap {
  const s = view?.status;
  if (!view || !s) {
    return {
      hasStatus: false,
      phase: view?.phase ?? 'synced',
      cooling: view?.cooling ?? false,
      pendingCount: 0,
      failedOnly: 0,
      delayedCount: 0,
      deadCount: 0,
      retryInSec: null,
    };
  }
  return {
    hasStatus: true,
    phase: view.phase,
    cooling: view.cooling,
    pendingCount: s.pendingCount,
    failedOnly: view.failedOnly,
    delayedCount: s.delayedCount,
    deadCount: s.deadCount,
    retryInSec: s.retryInSec ?? null,
  };
}

export function useSyncSnap(): SyncChipSnap {
  return useSlice('library.sync', selectSyncSnap, sameSyncSnap);
}

export function useSyncCopy(snap: SyncChipSnap): SyncCopy {
  const t = useT();
  const time = syncTimeText(t, snap.retryInSec);

  switch (snap.phase) {
    case 'relogin':
      return {
        state: snap.phase,
        label: t('syncChipRelogin'),
        hint: t('syncHintRelogin'),
        action: {
          label: t('syncSignIn'),
          run: () => void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {}),
          disabled: false,
        },
      };
    case 'dead':
      return {
        state: snap.phase,
        label: t('syncChipDead', { count: snap.deadCount }),
        hint: t('syncHintDead'),
        action: {
          label: t('retry'),
          run: () => void rpc('library.sync_retry', {}).catch(() => {}),
          disabled: snap.cooling,
        },
      };
    case 'delayed':
      return {
        state: snap.phase,
        label: t('syncChipDelayed', { time }),
        hint: t('syncHintDelayed', { count: snap.delayedCount, time }),
      };
    case 'failed':
      return {
        state: snap.phase,
        label: t('syncChipFailed', { count: snap.failedOnly }),
        hint: t('syncHintFailed'),
      };
    case 'syncing':
      return {
        state: snap.phase,
        label: t('syncChipSyncing', { count: snap.pendingCount }),
        hint: t('syncHintSyncing'),
      };
    default:
      return {
        state: snap.phase,
        label: t('syncChipSynced'),
        hint: t('syncHintSynced'),
      };
  }
}
