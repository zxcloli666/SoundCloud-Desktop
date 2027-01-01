import { memo, useRef, useState } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { SyncActionKind, SyncPhase } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import {
  AlertCircleIcon,
  Button,
  CheckIcon,
  ClockIcon,
  HeartIcon,
  ListMusicIcon,
  LockIcon,
  Menu,
  MessageCircleIcon,
  MusicNoteIcon,
  SparklesIcon,
  SyncIcon,
  UserPlusIcon,
} from '../ui';
import {
  type SyncBreakdownItem,
  type SyncChipSnap,
  type SyncCopy,
  useSyncCopy,
  useSyncSnap,
} from './syncCopy';
import './SyncStatus.css';

export function SyncKindIcon({ kind, size = 12 }: { kind: SyncActionKind; size?: number }) {
  switch (kind) {
    case 'likes':
      return <HeartIcon size={size} />;
    case 'follows':
      return <UserPlusIcon size={size} />;
    case 'playlists':
      return <ListMusicIcon size={size} />;
    case 'tracks':
      return <MusicNoteIcon size={size} />;
    case 'comments':
      return <MessageCircleIcon size={size} />;
    case 'reactions':
      return <SparklesIcon size={size} />;
    default:
      return <SyncIcon size={size} />;
  }
}

function StateIcon({ state }: { state: SyncPhase }) {
  const perf = useSlice('themes.look', (v) => v?.perf_mode ?? 'beauty');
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

export const SyncBreakdownPills = memo(function SyncBreakdownPills({
  items,
}: {
  items: readonly SyncBreakdownItem[];
}) {
  if (items.length === 0) return null;
  return (
    <ul className="sync-breakdown">
      {items.map((item) => (
        <li key={`${item.kind}:${item.tone}`} className={`sync-item is-${item.tone}`}>
          <span className="sync-item__ico" aria-hidden="true">
            <SyncKindIcon kind={item.kind} size={11} />
          </span>
          <span className="sync-item__lbl">{item.label}</span>
          <span className="sync-item__meta">{item.meta}</span>
        </li>
      ))}
    </ul>
  );
});

function SyncDetailsPopover({ copy, onClose }: { copy: SyncCopy; onClose: () => void }) {
  const t = useT();
  const caps = useCapabilities();
  const mobileCanStart = useSlice('desktop.mobile_sync', (s) =>
    Boolean(s?.can_start || s?.phase === 'needs_consent'),
  );
  const canStartMobileSync = caps.mobile_sync && mobileCanStart && copy.state !== 'relogin';

  return (
    <div className="sync-pop">
      {copy.connectedNote && (
        <div className="sync-pop__ok">
          <span className="sync-pop__dot" aria-hidden="true" />
          <span>{copy.connectedNote}</span>
        </div>
      )}
      <p className="sync-pop__hint">{copy.hint}</p>
      {copy.items.length > 0 && (
        <ul className="sync-pop__list">
          {copy.items.map((item) => (
            <li key={`${item.kind}:${item.tone}`} className={`sync-pop__row is-${item.tone}`}>
              <span className="sync-pop__name">
                <SyncKindIcon kind={item.kind} size={12} />
                <span>{item.label}</span>
              </span>
              <span className="sync-pop__meta">{item.meta}</span>
            </li>
          ))}
        </ul>
      )}
      {canStartMobileSync && (
        <div className="sync-pop__foot">
          <Button
            variant="primary"
            size="xs"
            pill
            onClick={() => {
              onClose();
              void rpc('mobile_sync.start').catch(() => {});
            }}
          >
            {t('syncMobileStart')}
          </Button>
        </div>
      )}
    </div>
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
  const t = useT();
  const copy = useSyncCopy(snap);
  const { state, label, hint, action } = copy;
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const hasPopover = withAction && !action && state !== 'synced';
  const isBtn = Boolean(withAction && (action || hasPopover));
  const cls = `sync-badge is-${state}${isBtn ? ' is-btn' : ''}${className ? ` ${className}` : ''}`;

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

  if (hasPopover) {
    return (
      <>
        <button
          ref={btnRef}
          type="button"
          aria-expanded={open}
          title={hint}
          onClick={() => setOpen((prev) => !prev)}
          className={cls}
          data-state={state}
        >
          <StateIcon state={state} />
          <span className="sync-badge__label">{label}</span>
        </button>
        <Menu
          open={open}
          anchorRef={btnRef}
          align="start"
          width={312}
          ariaLabel={t('syncTitle')}
          onClose={() => setOpen(false)}
        >
          <SyncDetailsPopover copy={copy} onClose={() => setOpen(false)} />
        </Menu>
      </>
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
