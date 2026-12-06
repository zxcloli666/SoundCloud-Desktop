import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ActivityItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { formatItemValue, itemTitle } from '../shell/ActivityRows';
import { DownloadIcon, SyncIcon, UploadIcon } from '../ui';
import { ActivityBar, MenuRoomRow, MenuSleepRow } from './MenuActivityRows';
import './MenuActivity.css';

const TRAY_UI: Partial<Record<ActivityItem['kind'], string>> = {
  bulk: 'tray-menu-download',
  sync: 'tray-menu-sync',
  import: 'tray-menu-import',
  autoSync: 'tray-menu-auto-sync',
  upload: 'tray-menu-upload',
  export: 'tray-menu-export',
  scan: 'tray-menu-scan',
  update: 'tray-menu-update-download',
};

function trayIcon(kind: ActivityItem['kind']) {
  if (kind === 'upload') return <UploadIcon size={13} />;
  if (kind === 'bulk' || kind === 'import' || kind === 'export' || kind === 'update') {
    return <DownloadIcon size={13} />;
  }
  return <SyncIcon size={13} />;
}

export const MenuActivity = memo(function MenuActivity() {
  const t = useT();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? true);
  const view = useSlice('ui.activity', (s) => s);

  if (!loggedIn || !view || view.totalCount === 0) return null;

  const nav = (route: string) => {
    void rpc('tray.open_route', { route }).catch(() => {});
    void rpc('tray.hide_menu').catch(() => {});
  };

  const bars = view.items
    .filter((i) => i.kind !== 'relocate' && i.kind !== 'room' && i.kind !== 'sleep')
    .slice(0, 3);
  const room = view.items.find((i) => i.kind === 'room');
  const sleep = view.items.find((i) => i.kind === 'sleep' && i.sleepKind !== null);

  if (bars.length === 0 && !room && !sleep) return null;

  return (
    <>
      <div className="tm-sep" />
      <section className="tm-activity" data-ui="tray-menu-activity">
        {bars.map((item) => {
          const onClick =
            item.kind === 'bulk'
              ? () => nav('offline')
              : item.kind === 'import'
                ? () => {
                    void rpc('import.open_dialog', null).catch(() => {});
                    void rpc('tray.show_window').catch(() => {});
                    void rpc('tray.hide_menu').catch(() => {});
                  }
                : undefined;
          const onCancel = !item.canCancel
            ? undefined
            : item.kind === 'bulk'
              ? () => void rpc('cache.bulk_cancel').catch(() => {})
              : item.kind === 'import'
                ? () => void rpc('import.stop').catch(() => {})
                : item.kind === 'export'
                  ? () => void rpc('library.export_cancel').catch(() => {})
                  : item.kind === 'upload' && item.id
                    ? () =>
                        void rpc('library.upload_cancel', { id: item.id as string }).catch(() => {})
                    : undefined;
          const onRetry = !item.canRetry
            ? undefined
            : item.kind === 'sync'
              ? () => void rpc('library.sync_retry', {}).catch(() => {})
              : item.kind === 'upload' && item.id
                ? () => void rpc('library.upload_retry', { id: item.id as string }).catch(() => {})
                : undefined;

          return (
            <div key={`${item.kind}:${item.id ?? ''}`}>
              <ActivityBar
                ui={TRAY_UI[item.kind] ?? `tray-menu-${item.kind}`}
                icon={trayIcon(item.kind)}
                title={itemTitle(item, t)}
                valueText={formatItemValue(item, t)}
                ratio={item.ratio ?? undefined}
                indeterminate={item.indeterminate}
                tone={item.tone}
                onClick={onClick}
                onCancel={onCancel}
                onRetry={onRetry}
                cancelLabel={t('cancel')}
                retryLabel={t('retry')}
              />
            </div>
          );
        })}
        {room && (
          <MenuRoomRow
            title={room.title ?? ''}
            onlineCount={room.onlineCount}
            onOpen={() => nav('rooms')}
          />
        )}
        {sleep?.sleepKind && <MenuSleepRow kind={sleep.sleepKind} endsAt={sleep.sleepEndsAt} />}
      </section>
    </>
  );
});
