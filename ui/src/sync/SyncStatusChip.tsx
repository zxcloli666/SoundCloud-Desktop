import { memo } from 'react';
import { useSlice } from '../core';
import type { SyncPhase } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { AlertCircleIcon, CheckIcon, ClockIcon, LockIcon, SyncIcon } from '../ui';
import { type SyncChipSnap, useSyncCopy, useSyncSnap } from './syncCopy';
import './SyncStatus.css';

function StateIcon({ state }: { state: SyncPhase }) {
  const perf = useSlice('themes.look', (v) => v?.perfMode ?? 'beauty');
  if (state === 'synced') return <CheckIcon size={11} />;
  if (state === 'delayed') return <ClockIcon size={11} />;
  if (state === 'relogin') return <LockIcon size={11} />;
  if (state === 'failed' || state === 'dead') return <AlertCircleIcon size={11} />;
  return (
    <span className={perf === 'light' ? 'sync-ico' : 'sync-ico is-spin'}>
      <SyncIcon size={11} />
    </span>
  );
}

export const SyncStatusBadge = memo(function SyncStatusBadge({
  snap,
  withAction = true,
  className = '',
}: {
  snap: SyncChipSnap;
  withAction?: boolean;
  className?: string;
}) {
  const { state, label, hint, action } = useSyncCopy(snap);
  const cls = `sync-badge is-${state}${withAction && action ? ' is-btn' : ''}${className ? ` ${className}` : ''}`;

  if (withAction && action) {
    return (
      <button
        type="button"
        title={hint}
        onClick={action.run}
        disabled={action.disabled}
        className={cls}
        data-state={state}
      >
        <StateIcon state={state} />
        <span className="sync-badge__label">{label}</span>
        <span className="sync-badge__act">{action.label}</span>
      </button>
    );
  }

  return (
    <span title={hint} className={cls} data-state={state}>
      <StateIcon state={state} />
      <span className="sync-badge__label">{label}</span>
    </span>
  );
});

export const SyncStatusChip = memo(function SyncStatusChip({
  enabled = true,
  quietWhenSynced = false,
  className,
}: {
  enabled?: boolean;
  quietWhenSynced?: boolean;
  className?: string;
}) {
  const snap = useSyncSnap();
  if (!snap.hasStatus || (quietWhenSynced && snap.phase === 'synced')) return null;
  return (
    <ProfileScope id="sync-status-chip">
      <SyncStatusBadge snap={snap} withAction={enabled} className={className} />
    </ProfileScope>
  );
});
