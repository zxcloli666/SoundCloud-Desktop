import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { StorageRelocateErrorKind, StorageRelocateProgressView } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { type MessageKey, useT } from '../../i18n';
import { AlertCircleIcon, Button, Meter, Modal, useFormatBytes } from '../../ui';

const ERROR_KEYS: Record<StorageRelocateErrorKind, MessageKey> = {
  busy: 'stStorageErrBusy',
  missing: 'stStorageErrMissing',
  same: 'stStorageErrSame',
  nested: 'stStorageErrNested',
  not_writable: 'stStorageErrNotWritable',
  no_space: 'stStorageErrNoSpace',
  sandboxed: 'stStorageErrSandboxed',
  failed: 'stStorageErrFailed',
};

function sameProgress(
  a: StorageRelocateProgressView | null,
  b: StorageRelocateProgressView | null,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.files === b.files &&
    a.total_files === b.total_files &&
    a.bytes === b.bytes &&
    a.total_bytes === b.total_bytes
  );
}

const ConfirmDetails = memo(function ConfirmDetails({
  error,
}: {
  error: StorageRelocateErrorKind | null;
}) {
  const t = useT();
  const formatBytes = useFormatBytes();
  const cacheBytes = useSlice(
    'ui.settings_storage',
    (s) => (s?.audio_bytes ?? 0) + (s?.liked_bytes ?? 0),
  );

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
      <div className="set-muted">{t('stStorageMoveSize', { size: formatBytes(cacheBytes) })}</div>
      <div className="set-muted">{t('stStorageOldRemoved')}</div>
      {error && (
        <div className="set-notice" data-tone="bad" style={{ margin: 0 }}>
          <span className="set-notice__icon">
            <AlertCircleIcon size={14} />
          </span>
          <span>{t(ERROR_KEYS[error])}</span>
        </div>
      )}
    </div>
  );
});

const RelocateProgressLeaf = memo(function RelocateProgressLeaf() {
  const t = useT();
  const formatBytes = useFormatBytes();
  const progress = useSlice('ui.settings_relocate', (r) => r?.progress ?? null, sameProgress);

  return (
    <ProfileScope id="storage-relocate-progress">
      <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
        <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
          <span style={{ fontSize: 12.5 }}>
            {progress && progress.total_files > 0
              ? t('stStorageMoveFiles', {
                  files: progress.files,
                  total: progress.total_files,
                })
              : t('stStorageMovePreparing')}
          </span>
          {progress && progress.total_bytes > 0 && (
            <span className="set-muted">
              {formatBytes(progress.bytes)} / {formatBytes(progress.total_bytes)}
            </span>
          )}
        </div>
        <Meter value={progress?.ratio ?? 0} tone="accent" />
        <span className="set-muted">{t('stStorageMoveKeepOpen')}</span>
      </div>
    </ProfileScope>
  );
});

export const StorageRelocateDialog = memo(function StorageRelocateDialog() {
  const t = useT();
  const open = useSlice('ui.settings_relocate', (r) => r?.open ?? false);
  const phase = useSlice('ui.settings_relocate', (r) => r?.phase ?? 'idle');
  const fromPath = useSlice('ui.settings_relocate', (r) => r?.from_path ?? '');
  const displayTarget = useSlice('ui.settings_relocate', (r) => r?.display_target ?? '');
  const busy = useSlice('ui.settings_relocate', (r) => r?.busy ?? false);
  const error = useSlice('ui.settings_relocate', (r) => r?.error ?? null);

  const close = () => {
    if (!busy) void rpc('ui.settings_storage_cancel').catch(() => {});
  };

  const confirm = (moveFiles: boolean) => {
    if (busy) return;
    void rpc('ui.settings_storage_confirm', { move_files: moveFiles }).catch(() => {});
  };

  return (
    <ProfileScope id="storage-relocate-dialog">
      <Modal
        open={open}
        title={t('stStorageMoveTitle')}
        subtitle={t('stStorageMoveDesc')}
        closeLabel={t('close')}
        onClose={close}
        footer={
          phase === 'confirm' ? (
            <div className="set-reloc-actions">
              <Button variant="primary" size="md" onClick={() => confirm(true)}>
                {t('stStorageMoveAndRestart')}
              </Button>
              <Button variant="default" size="md" onClick={() => confirm(false)}>
                {t('stStorageStartEmpty')}
              </Button>
            </div>
          ) : undefined
        }
      >
        <div className="set-reloc-route">
          <div className="set-reloc-box">
            <div className="set-reloc-box__lbl">{t('stStorageFrom')}</div>
            <div className="set-reloc-box__path" title={fromPath}>
              <bdi>{fromPath}</bdi>
            </div>
          </div>
          <span className="set-muted">→</span>
          <div className="set-reloc-box" data-accent="true">
            <div className="set-reloc-box__lbl">{t('stStorageTo')}</div>
            <div className="set-reloc-box__path" title={displayTarget}>
              <bdi>{displayTarget}</bdi>
            </div>
          </div>
        </div>

        {phase === 'confirm' && <ConfirmDetails error={error} />}
        {phase === 'moving' && <RelocateProgressLeaf />}
        {phase === 'restarting' && (
          <div style={{ fontSize: 13, fontWeight: 500 }}>{t('stStorageRestarting')}</div>
        )}
      </Modal>
    </ProfileScope>
  );
});
