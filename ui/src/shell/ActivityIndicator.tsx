import { memo, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { SleepKind, SyncPhase } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import { ActivityIcon, DownloadIcon, Menu, SyncIcon } from '../ui';
import { ActivityPopoverBody, type JobItem } from './ActivityRows';
import './ActivityIndicator.css';

type Pair = { done: number; total: number };
type SyncInfo = { phase: SyncPhase; pending: number };
type UpdateDl = { done: number; total: number | null };
type RoomInfo = { title: string; onlineCount: number };
type SleepInfo = { kind: SleepKind; endsAt: number | null };

const samePair = (a: Pair | null, b: Pair | null) =>
  a === b || (Boolean(a && b) && a!.done === b!.done && a!.total === b!.total);
const sameSync = (a: SyncInfo | null, b: SyncInfo | null) =>
  a === b || (Boolean(a && b) && a!.phase === b!.phase && a!.pending === b!.pending);
const sameUpdate = (a: UpdateDl | null, b: UpdateDl | null) =>
  a === b || (Boolean(a && b) && a!.done === b!.done && a!.total === b!.total);
const sameRoom = (a: RoomInfo | null, b: RoomInfo | null) =>
  a === b || (Boolean(a && b) && a!.title === b!.title && a!.onlineCount === b!.onlineCount);
const sameSleep = (a: SleepInfo | null, b: SleepInfo | null) =>
  a === b || (Boolean(a && b) && a!.kind === b!.kind && a!.endsAt === b!.endsAt);

export const ActivityIndicator = memo(function ActivityIndicator() {
  const t = useT();
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);

  const bulk = useSlice(
    'cache.bulk',
    (b): Pair | null => {
      const a = b?.active;
      return a && (a.phase === 'start' || a.phase === 'progress') && a.total > 0
        ? { done: a.done, total: a.total }
        : null;
    },
    samePair,
  );
  const libSync = useSlice(
    'library.sync',
    (s): SyncInfo | null =>
      s && s.phase !== 'synced' ? { phase: s.phase, pending: s.status?.pendingCount ?? 0 } : null,
    sameSync,
  );
  const imp = useSlice(
    'import.state',
    (s): Pair | null =>
      s && (s.phase === 'running' || s.phase === 'saving' || s.phase === 'stopping')
        ? {
            done: s.phase === 'saving' ? s.saveDone : (s.progress?.current ?? 0),
            total: s.phase === 'saving' ? s.saveTotal : (s.progress?.total ?? 0),
          }
        : null,
    samePair,
  );
  const autoSync = useSlice('import.sync', (s) =>
    s?.running ? (s.entries.find((e) => e.id === s.running)?.title ?? '') : null,
  );
  const activeUploadId = useSlice('ui.upload_dialog', (d) => d?.activeId ?? null);
  const firstUpload = useSlice(`upload:${activeUploadId ?? ''}`, (u) =>
    activeUploadId && u && u.phase !== 'done' && u.phase !== 'cancelled' ? activeUploadId : null,
  );
  const exp = useSlice(
    'library.export',
    (e): Pair | null =>
      e && (e.status === 'preparing' || e.status === 'running')
        ? { done: e.done, total: e.total }
        : null,
    samePair,
  );
  const localScan = useSlice(
    'local.import',
    (l): Pair | null => (l?.scanning && l.scanning.total > 0 ? l.scanning : null),
    samePair,
  );
  const relocate = useSlice(
    'storage.location',
    (s): Pair | null =>
      s?.relocating && s.progress ? { done: s.progress.files, total: s.progress.totalFiles } : null,
    samePair,
  );
  const updateDl = useSlice(
    'updater.status',
    (u): UpdateDl | null =>
      u?.phase.name === 'downloading' ? { done: u.phase.done, total: u.phase.total } : null,
    sameUpdate,
  );
  const room = useSlice(
    'rooms.state',
    (r): RoomInfo | null =>
      r && r.phase !== 'idle'
        ? { title: r.title || r.code || '', onlineCount: r.onlineCount }
        : null,
    sameRoom,
  );
  const sleep = useSlice(
    'player.sleep',
    (s): SleepInfo | null => (s?.kind ? { kind: s.kind, endsAt: s.endsAt } : null),
    sameSleep,
  );

  const jobs: JobItem[] = [];
  let hasError = false;
  let pillRatio: number | null = null;

  if (bulk) {
    pillRatio = bulk.done / bulk.total;
    jobs.push({
      key: 'bulk',
      icon: <DownloadIcon size={13} />,
      title: t('activityDownloads'),
      value: `${bulk.done} / ${bulk.total}`,
      ratio: pillRatio,
      onOpen: () => {
        setOpen(false);
        navigate('/offline');
      },
      onCancel: () => void rpc('cache.bulk_cancel').catch(() => {}),
    });
  }
  if (libSync) {
    const isErr = libSync.phase !== 'syncing';
    if (isErr) hasError = true;
    jobs.push({
      key: 'sync',
      icon: <SyncIcon size={13} />,
      title: isErr ? t('activitySyncError') : t('activitySync'),
      value:
        !isErr && libSync.pending > 0
          ? t('activitySyncLeft', { count: libSync.pending })
          : undefined,
      ratio: isErr ? 1 : 0,
      indeterminate: !isErr,
      tone: isErr ? 'danger' : 'info',
      onRetry: isErr ? () => void rpc('library.sync_retry', {}).catch(() => {}) : undefined,
    });
  }
  if (imp) {
    const r = imp.total > 0 ? imp.done / imp.total : 0;
    if (pillRatio === null && imp.total > 0) pillRatio = r;
    jobs.push({
      key: 'import',
      icon: <DownloadIcon size={13} />,
      title: t('activityImport'),
      value: imp.total > 0 ? `${imp.done} / ${imp.total}` : undefined,
      ratio: r,
      indeterminate: imp.total <= 0,
      onOpen: () => {
        setOpen(false);
        void rpc('import.open_dialog', null).catch(() => {});
      },
      onCancel: () => void rpc('import.stop').catch(() => {}),
    });
  }
  if (autoSync !== null) {
    jobs.push({
      key: 'auto-sync',
      icon: <SyncIcon size={13} />,
      title: autoSync || t('activityAutoSync'),
      indeterminate: true,
    });
  }
  if (exp) {
    jobs.push({
      key: 'export',
      icon: <DownloadIcon size={13} />,
      title: t('activityExport'),
      value: exp.total > 0 ? `${exp.done} / ${exp.total}` : undefined,
      ratio: exp.total > 0 ? exp.done / exp.total : 0,
      indeterminate: exp.total <= 0,
      onCancel: () => void rpc('library.export_cancel').catch(() => {}),
    });
  }
  if (localScan) {
    jobs.push({
      key: 'scan',
      icon: <SyncIcon size={13} />,
      title: t('activityScan'),
      value: `${localScan.done} / ${localScan.total}`,
      ratio: localScan.done / localScan.total,
    });
  }
  if (relocate) {
    jobs.push({
      key: 'relocate',
      icon: <SyncIcon size={13} />,
      title: t('activityRelocate'),
      value: relocate.total > 0 ? `${relocate.done} / ${relocate.total}` : undefined,
      ratio: relocate.total > 0 ? relocate.done / relocate.total : 0,
      indeterminate: relocate.total <= 0,
    });
  }
  if (updateDl) {
    const r = updateDl.total && updateDl.total > 0 ? updateDl.done / updateDl.total : 0;
    jobs.push({
      key: 'update',
      icon: <DownloadIcon size={13} />,
      title: t('activityUpdate'),
      value: updateDl.total ? `${Math.round(r * 100)}%` : undefined,
      ratio: r,
      indeterminate: !updateDl.total,
      tone: 'accent',
    });
  }

  const totalCount = jobs.length + (firstUpload ? 1 : 0) + (room ? 1 : 0) + (sleep ? 1 : 0);
  if (totalCount === 0) return null;

  const summary =
    bulk && totalCount === 1
      ? `${bulk.done}/${bulk.total}`
      : (jobs[0]?.value ?? t('activityRunning', { count: totalCount }));

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        className={hasError ? 'sh-act-pill is-warn' : 'sh-act-pill'}
        data-ui="activity-indicator"
        aria-expanded={open}
        aria-label={t('activity')}
        title={t('activity')}
        onClick={() => setOpen((prev) => !prev)}
      >
        <span className="sh-act-pill__dot" aria-hidden="true" />
        <ActivityIcon size={13} />
        <span className="sh-act-pill__text">{summary}</span>
        {pillRatio !== null && (
          <span className="sh-act-pill__bar" aria-hidden="true">
            <span style={{ width: `${Math.round(pillRatio * 100)}%` }} />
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
        <ActivityPopoverBody
          jobs={jobs}
          firstUpload={firstUpload}
          room={room}
          sleep={sleep}
          onClose={() => setOpen(false)}
        />
      </Menu>
    </>
  );
});
