import type { ReactNode } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { ActivityItem } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { navigate } from '../router';
import { openSettings } from '../settings/openSettings';
import { useSyncCopy, useSyncSnap } from '../sync';
import {
  AlertCircleIcon,
  Button,
  ClockIcon,
  CloseIcon,
  DownloadIcon,
  FolderInputIcon,
  formatExportSkipped,
  IconButton,
  LockIcon,
  Meter,
  type MeterTone,
  MoonIcon,
  SparklesIcon,
  SyncIcon,
  UploadIcon,
  UsersIcon,
} from '../ui';

export function formatItemValue(
  item: ActivityItem,
  t: ReturnType<typeof useT>,
): string | undefined {
  switch (item.kind) {
    case 'bulk':
    case 'scan':
      return item.total ? `${item.done} / ${item.total}` : undefined;
    case 'import':
    case 'relocate':
      return item.total ? `${item.done} / ${item.total}` : undefined;
    case 'export':
      return item.status !== 'preparing' && item.total ? `${item.done} / ${item.total}` : undefined;
    case 'sync':
      return item.status !== 'error' && item.pending > 0
        ? t('activitySyncLeft', { count: item.pending })
        : undefined;
    case 'upload':
    case 'update':
    case 'lyrics_model':
    case 'lyrics_align':
      return item.pct !== null ? `${item.pct}%` : undefined;
    default:
      return undefined;
  }
}

export function itemTitle(item: ActivityItem, t: ReturnType<typeof useT>): string {
  switch (item.kind) {
    case 'bulk':
      return t('activityDownloads');
    case 'sync':
      if (item.status === 'waiting') return t('activitySyncWaiting');
      return item.status === 'error' ? t('activitySyncError') : t('activitySync');
    case 'import':
      return t('activityImport');
    case 'auto_sync':
      return item.title || t('activityAutoSync');
    case 'upload':
      return item.title || t('activityUpload');
    case 'export':
      if (item.status === 'stopping') return t('saveExportStopping');
      if (item.status === 'preparing') return t('saveCachePreparing');
      return t('saveExportProgress');
    case 'scan':
      return t('activityScan');
    case 'relocate':
      return t('activityRelocate');
    case 'update':
      return t('activityUpdate');
    case 'lyrics_model':
      return t('activityLyricsModel');
    case 'lyrics_align':
      return item.title || t('activityLyricsAlign');
    case 'room':
      return item.title || t('activityRoom');
    case 'sleep':
      return t('activitySleep');
  }
}

function itemIcon(item: ActivityItem): ReactNode {
  switch (item.kind) {
    case 'bulk':
    case 'import':
    case 'update':
    case 'lyrics_model':
      return <DownloadIcon size={13} />;
    case 'lyrics_align':
      return <SparklesIcon size={13} />;
    case 'export':
      return <FolderInputIcon size={13} />;
    case 'upload':
      return <UploadIcon size={13} />;
    default:
      return <SyncIcon size={13} />;
  }
}

function SyncJobCard({ item, onClose }: { item: ActivityItem; onClose: () => void }) {
  const t = useT();
  const caps = useCapabilities();
  const snap = useSyncSnap();
  const copy = useSyncCopy(snap);
  const mobileSync = useSlice('desktop.mobile_sync', (s) => s);
  const hasPending =
    snap.pendingCount > 0 ||
    snap.delayedCount > 0 ||
    snap.failedOnly > 0 ||
    item.pending > 0 ||
    (mobileSync?.pending ?? 0) > 0;
  const mobileCanStart =
    mobileSync?.phase !== 'syncing' &&
    Boolean(mobileSync?.can_start || mobileSync?.phase === 'needs_consent' || hasPending);
  const canStartMobileSync = caps.mobile_sync && mobileCanStart && copy.state !== 'relogin';
  const title =
    copy.state === 'delayed'
      ? t('activitySyncWaiting')
      : copy.state === 'relogin'
        ? t('syncChipRelogin')
        : copy.state === 'dead'
          ? t('activitySyncError')
          : t('activitySync');
  const icon =
    copy.state === 'delayed' ? (
      <ClockIcon size={13} />
    ) : copy.state === 'relogin' ? (
      <LockIcon size={13} />
    ) : copy.state === 'dead' ? (
      <AlertCircleIcon size={13} />
    ) : (
      <SyncIcon size={13} />
    );
  const showMeter = item.indeterminate || item.ratio !== null;

  return (
    <div
      className="sh-act-job is-clickable"
      onClick={() => {
        onClose();
        openSettings('account');
      }}
    >
      <div className="sh-act-job__head is-wrap">
        <span className="sh-act-job__name">
          {icon}
          <span className="sh-act-job__title">{title}</span>
        </span>
        <span className="sh-act-job__meta">
          {canStartMobileSync ? (
            <Button
              variant="primary"
              size="xs"
              pill
              onClick={(e) => {
                e.stopPropagation();
                onClose();
                void rpc('mobile_sync.start').catch(() => {});
              }}
            >
              {t('syncMobileStart')}
            </Button>
          ) : copy.action ? (
            <Button
              variant="warn"
              size="xs"
              pill
              disabled={copy.action.disabled}
              onClick={(e) => {
                e.stopPropagation();
                copy.action?.run();
              }}
            >
              {copy.action.label}
            </Button>
          ) : (
            <span className="sh-act-job__val">{copy.label}</span>
          )}
        </span>
      </div>
      <div className="sh-act-job__sub is-wrap">{copy.hint}</div>
      {copy.items.length > 1 && (
        <div className="sh-act-job__sub is-wrap">
          {copy.items.map((entry) => `${entry.label} (${entry.meta})`).join(' · ')}
        </div>
      )}
      {showMeter && (
        <Meter
          value={item.ratio ?? undefined}
          indeterminate={item.indeterminate}
          tone={item.tone}
          size="sm"
          label={title}
        />
      )}
    </div>
  );
}

function JobCard({ item, onClose }: { item: ActivityItem; onClose: () => void }) {
  const t = useT();
  const lang = useLang();
  const title = itemTitle(item, t);
  const value = formatItemValue(item, t);
  const tone: MeterTone = item.tone;

  const onOpen =
    item.kind === 'bulk'
      ? () => {
          onClose();
          navigate('/offline');
        }
      : item.kind === 'import'
        ? () => {
            onClose();
            void rpc('import.open_dialog', null).catch(() => {});
          }
        : item.kind === 'upload'
          ? () => {
              onClose();
              void rpc('ui.set_upload_open', { open: true }).catch(() => {});
            }
          : item.kind === 'lyrics_model'
            ? () => {
                onClose();
                openSettings('audio');
              }
            : item.kind === 'lyrics_align' && item.id
              ? () => {
                  onClose();
                  void rpc('ui.lyrics_sync_open', { urn: item.id as string }).catch(() => {});
                }
              : undefined;

  const onCancel = !item.can_cancel
    ? undefined
    : item.kind === 'bulk'
      ? () => void rpc('cache.bulk_cancel').catch(() => {})
      : item.kind === 'import'
        ? () => void rpc('import.stop').catch(() => {})
        : item.kind === 'export'
          ? () => void rpc('library.export_cancel').catch(() => {})
          : item.kind === 'upload' && item.id
            ? () => void rpc('library.upload_cancel', { id: item.id as string }).catch(() => {})
            : item.kind === 'lyrics_model'
              ? () => void rpc('lyrics_align.model_cancel').catch(() => {})
              : item.kind === 'lyrics_align'
                ? () =>
                    void rpc('lyrics_align.cancel', item.id ? { urn: item.id } : {}).catch(() => {})
                : undefined;

  const onRetry = !item.can_retry
    ? undefined
    : item.kind === 'sync'
      ? () => void rpc('library.sync_retry', {}).catch(() => {})
      : item.kind === 'upload' && item.id
        ? () => void rpc('library.upload_retry', { id: item.id as string }).catch(() => {})
        : undefined;

  const failedText =
    item.kind === 'export' && item.failed > 0
      ? t('offlineFailedCount', { count: item.failed })
      : undefined;
  const skippedText =
    item.kind === 'export' && item.skipped > 0
      ? formatExportSkipped(t, lang, item.skipped)
      : undefined;

  return (
    <div className={onOpen ? 'sh-act-job is-clickable' : 'sh-act-job'} onClick={onOpen}>
      <div className="sh-act-job__head">
        <span className="sh-act-job__name">
          {itemIcon(item)}
          <span className="sh-act-job__title">{title}</span>
          {item.badge && <span className="sh-act-job__badge">{item.badge}</span>}
        </span>
        <span className="sh-act-job__meta">
          {onRetry ? (
            <Button
              variant="warn"
              size="xs"
              pill
              onClick={(e) => {
                e.stopPropagation();
                onRetry();
              }}
            >
              {t('retry')}
            </Button>
          ) : (
            value && <span className="sh-act-job__val">{value}</span>
          )}
          {onCancel && (
            <IconButton
              variant="subtle"
              size="xs"
              round
              aria-label={t('cancel')}
              icon={<CloseIcon size={9} />}
              onClick={(e) => {
                e.stopPropagation();
                onCancel();
              }}
            />
          )}
        </span>
      </div>
      {item.subtitle && <div className="sh-act-job__sub">{item.subtitle}</div>}
      {failedText && <div className="sh-act-job__fail">{failedText}</div>}
      {skippedText && <div className="sh-act-job__skip">{skippedText}</div>}
      <Meter
        value={item.ratio ?? undefined}
        indeterminate={item.indeterminate}
        tone={tone}
        size="sm"
        label={title}
      />
    </div>
  );
}

export function ActivityPopoverBody({
  items,
  onClose,
}: {
  items: readonly ActivityItem[];
  onClose: () => void;
}) {
  const t = useT();
  return (
    <div className="sh-act-pop">
      <div className="sh-act-pop__head">{t('activity')}</div>
      {items.map((item) => {
        if (item.kind === 'room') {
          return (
            <div
              key="room"
              className="sh-act-chip is-clickable"
              onClick={() => {
                onClose();
                void rpc('ui.together_set_open', { open: true, view: 'live' }).catch(() => {});
              }}
            >
              <span className="sh-act-chip__l">
                <UsersIcon size={13} />
                <span>{item.title || t('activityRoom')}</span>
              </span>
              <span className="sh-act-chip__r">
                <span>{item.online_count}</span>
                <IconButton
                  variant="subtle"
                  size="xs"
                  round
                  aria-label={t('leave')}
                  icon={<CloseIcon size={9} />}
                  onClick={(e) => {
                    e.stopPropagation();
                    void rpc('rooms.leave').catch(() => {});
                  }}
                />
              </span>
            </div>
          );
        }
        if (item.kind === 'sleep' && item.sleep_kind) {
          return (
            <div key="sleep" className="sh-act-chip">
              <span className="sh-act-chip__l">
                <MoonIcon size={13} />
                <span>{t('activitySleep')}</span>
              </span>
              <span className="sh-act-chip__r">
                <span>{item.sleep_kind === 'track' ? t('sleepEndOfTrack') : '...'}</span>
                <IconButton
                  variant="subtle"
                  size="xs"
                  round
                  aria-label={t('cancel')}
                  icon={<CloseIcon size={9} />}
                  onClick={() => void rpc('sleep.cancel').catch(() => {})}
                />
              </span>
            </div>
          );
        }
        if (item.kind === 'sync') {
          return <SyncJobCard key="sync" item={item} onClose={onClose} />;
        }
        return <JobCard key={`${item.kind}:${item.id ?? ''}`} item={item} onClose={onClose} />;
      })}
    </div>
  );
}
