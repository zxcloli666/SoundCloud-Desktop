import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../core';
import type { SleepKind, SyncPhase } from '../core/gen/rpc';
import { useT } from '../i18n';
import { DownloadIcon, SyncIcon } from '../ui';
import { ActivityBar, MenuRoomRow, MenuSleepRow, MenuUploadBar } from './MenuActivityRows';
import './MenuActivity.css';

type Pair = { done: number; total: number };

function samePair(a: Pair | null, b: Pair | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.done === b.done && a.total === b.total;
}

type SyncInfo = { phase: SyncPhase; pending: number };

function sameSync(a: SyncInfo | null, b: SyncInfo | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.phase === b.phase && a.pending === b.pending;
}

type UpdateDl = { done: number; total: number | null };

function sameUpdateDl(a: UpdateDl | null, b: UpdateDl | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.done === b.done && a.total === b.total;
}

type RoomInfo = { title: string; onlineCount: number };

function sameRoom(a: RoomInfo | null, b: RoomInfo | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.title === b.title && a.onlineCount === b.onlineCount;
}

type SleepInfo = { kind: SleepKind; endsAt: number | null };

function sameSleep(a: SleepInfo | null, b: SleepInfo | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.kind === b.kind && a.endsAt === b.endsAt;
}

export const MenuActivity = memo(function MenuActivity() {
  const t = useT();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? true);
  const bulk = useSlice(
    'cache.bulk',
    (b): Pair | null => {
      const active = b?.active;
      if (
        !active ||
        (active.phase !== 'start' && active.phase !== 'progress') ||
        active.total <= 0
      ) {
        return null;
      }
      return { done: active.done, total: active.total };
    },
    samePair,
  );
  const imp = useSlice(
    'import.state',
    (s): Pair | null => {
      if (!s || (s.phase !== 'running' && s.phase !== 'saving' && s.phase !== 'stopping')) {
        return null;
      }
      return {
        done: s.phase === 'saving' ? s.saveDone : (s.progress?.current ?? 0),
        total: s.phase === 'saving' ? s.saveTotal : (s.progress?.total ?? 0),
      };
    },
    samePair,
  );
  const autoSyncTitle = useSlice('import.sync', (s) => {
    if (!s?.running) return null;
    return s.entries.find((e) => e.id === s.running)?.title ?? '';
  });
  const libSync = useSlice(
    'library.sync',
    (s): SyncInfo | null =>
      s && s.phase !== 'synced' ? { phase: s.phase, pending: s.status?.pendingCount ?? 0 } : null,
    sameSync,
  );
  const firstUpload = useSlice('library.uploads', (list) => list?.[0] ?? null);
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
  const updateDl = useSlice(
    'updater.status',
    (u): UpdateDl | null =>
      u?.phase.name === 'downloading' ? { done: u.phase.done, total: u.phase.total } : null,
    sameUpdateDl,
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

  if (!loggedIn) return null;

  const nav = (route: string) => {
    void rpc('tray.open_route', { route }).catch(() => {});
    void rpc('tray.hide_menu').catch(() => {});
  };

  const bars: Array<{ key: string; node: ReactNode }> = [];

  if (bulk) {
    bars.push({
      key: 'bulk',
      node: (
        <ActivityBar
          ui="tray-menu-download"
          icon={<DownloadIcon size={13} />}
          title={t('activityDownloads')}
          valueText={`${bulk.done} / ${bulk.total}`}
          ratio={bulk.done / bulk.total}
          onClick={() => nav('offline')}
          onCancel={() => void rpc('cache.bulk_cancel').catch(() => {})}
          cancelLabel={t('cancel')}
        />
      ),
    });
  }

  if (libSync) {
    const isErr =
      libSync.phase === 'failed' ||
      libSync.phase === 'delayed' ||
      libSync.phase === 'dead' ||
      libSync.phase === 'relogin';
    bars.push({
      key: 'sync',
      node: (
        <ActivityBar
          ui="tray-menu-sync"
          icon={<SyncIcon size={13} />}
          title={isErr ? t('activitySyncError') : t('activitySync')}
          valueText={
            !isErr && libSync.pending > 0
              ? t('activitySyncLeft', { count: libSync.pending })
              : undefined
          }
          ratio={isErr ? 1 : 0}
          indeterminate={!isErr}
          tone={isErr ? 'danger' : 'info'}
          onRetry={isErr ? () => void rpc('library.sync_retry', {}).catch(() => {}) : undefined}
          retryLabel={t('retry')}
        />
      ),
    });
  }

  if (imp) {
    bars.push({
      key: 'import',
      node: (
        <ActivityBar
          ui="tray-menu-import"
          icon={<DownloadIcon size={13} />}
          title={t('activityImport')}
          valueText={imp.total > 0 ? `${imp.done} / ${imp.total}` : undefined}
          ratio={imp.total > 0 ? imp.done / imp.total : 0}
          indeterminate={imp.total <= 0}
          onClick={() => {
            void rpc('import.open_dialog', null).catch(() => {});
            void rpc('tray.show_window').catch(() => {});
            void rpc('tray.hide_menu').catch(() => {});
          }}
          onCancel={() => void rpc('import.stop').catch(() => {})}
          cancelLabel={t('cancel')}
        />
      ),
    });
  }

  if (autoSyncTitle !== null) {
    bars.push({
      key: 'auto-sync',
      node: (
        <ActivityBar
          ui="tray-menu-auto-sync"
          icon={<SyncIcon size={13} />}
          title={autoSyncTitle || t('activityAutoSync')}
          indeterminate
        />
      ),
    });
  }

  if (firstUpload) {
    bars.push({ key: 'upload', node: <MenuUploadBar id={firstUpload} /> });
  }

  if (exp) {
    bars.push({
      key: 'export',
      node: (
        <ActivityBar
          ui="tray-menu-export"
          icon={<DownloadIcon size={13} />}
          title={t('activityExport')}
          valueText={exp.total > 0 ? `${exp.done} / ${exp.total}` : undefined}
          ratio={exp.total > 0 ? exp.done / exp.total : 0}
          indeterminate={exp.total <= 0}
          onCancel={() => void rpc('library.export_cancel').catch(() => {})}
          cancelLabel={t('cancel')}
        />
      ),
    });
  }

  if (localScan) {
    bars.push({
      key: 'scan',
      node: (
        <ActivityBar
          ui="tray-menu-scan"
          icon={<SyncIcon size={13} />}
          title={t('activityScan')}
          valueText={`${localScan.done} / ${localScan.total}`}
          ratio={localScan.done / localScan.total}
        />
      ),
    });
  }

  if (updateDl) {
    const ratio = updateDl.total && updateDl.total > 0 ? updateDl.done / updateDl.total : 0;
    bars.push({
      key: 'update-dl',
      node: (
        <ActivityBar
          ui="tray-menu-update-download"
          icon={<DownloadIcon size={13} />}
          title={t('activityUpdate')}
          valueText={
            updateDl.total && updateDl.total > 0 ? `${Math.round(ratio * 100)}%` : undefined
          }
          ratio={ratio}
          indeterminate={!updateDl.total}
          tone="accent"
        />
      ),
    });
  }

  const visibleBars = bars.slice(0, 3);
  if (visibleBars.length === 0 && !room && !sleep) return null;

  return (
    <>
      <div className="tm-sep" />
      <section className="tm-activity" data-ui="tray-menu-activity">
        {visibleBars.map((item) => (
          <div key={item.key}>{item.node}</div>
        ))}
        {room && (
          <MenuRoomRow
            title={room.title}
            onlineCount={room.onlineCount}
            onOpen={() => nav('rooms')}
          />
        )}
        {sleep && <MenuSleepRow kind={sleep.kind} endsAt={sleep.endsAt} />}
      </section>
    </>
  );
});
