import { memo, useEffect, useState } from 'react';
import { onEvent, rpc, useSlice } from '../../core';
import type { StorageRelocateProgress } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { AlertCircleIcon, Button, Meter, Modal, useFormatBytes } from '../../ui';

type Phase = 'confirm' | 'moving' | 'restarting';

const ERROR_KEYS: Record<string, MessageKey> = {
  busy: 'stStorageErrBusy',
  missing: 'stStorageErrMissing',
  same: 'stStorageErrSame',
  nested: 'stStorageErrNested',
  not_writable: 'stStorageErrNotWritable',
  no_space: 'stStorageErrNoSpace',
  sandboxed: 'stStorageErrSandboxed',
};

function mapRelocateError(err: unknown): MessageKey {
  const raw = err instanceof Error ? err.message : String(err ?? '');
  for (const [code, key] of Object.entries(ERROR_KEYS)) {
    if (raw.includes(code)) return key;
  }
  return 'stStorageErrFailed';
}

export const StorageRelocateDialog = memo(function StorageRelocateDialog({
  open,
  fromPath,
  target,
  displayTarget,
  cacheBytes,
  onClose,
}: {
  open: boolean;
  fromPath: string;
  target: string | null;
  displayTarget: string;
  cacheBytes: number;
  onClose: () => void;
}) {
  const t = useT();
  const formatBytes = useFormatBytes();
  const sliceProgress = useSlice('storage.location', (s) => s?.progress ?? null);
  const [phase, setPhase] = useState<Phase>('confirm');
  const [liveProgress, setLiveProgress] = useState<StorageRelocateProgress | null>(null);
  const [errorKey, setErrorKey] = useState<MessageKey | null>(null);

  useEffect(() => {
    if (!open) return;
    setPhase('confirm');
    setLiveProgress(null);
    setErrorKey(null);
  }, [open]);

  useEffect(() => {
    if (!open) return;
    return onEvent('storage.relocate_progress', (payload) => {
      if (payload) setLiveProgress(payload as StorageRelocateProgress);
    });
  }, [open]);

  const busy = phase !== 'confirm';
  const progress = liveProgress ?? sliceProgress;
  const ratio =
    progress && progress.totalBytes > 0
      ? Math.min(1, progress.bytes / progress.totalBytes)
      : progress && progress.totalFiles > 0
        ? Math.min(1, progress.files / progress.totalFiles)
        : 0;

  const run = (moveFiles: boolean) => {
    if (busy) return;
    setErrorKey(null);
    setLiveProgress(null);
    setPhase('moving');
    void rpc('storage.relocate', { target, moveFiles })
      .then(() => {
        setPhase('restarting');
        return rpc('app.restart');
      })
      .catch((err: unknown) => {
        setErrorKey(mapRelocateError(err));
        setPhase('confirm');
      });
  };

  return (
    <Modal
      open={open}
      title={t('stStorageMoveTitle')}
      subtitle={t('stStorageMoveDesc')}
      closeLabel={t('close')}
      onClose={() => {
        if (!busy) onClose();
      }}
      footer={
        phase === 'confirm' ? (
          <div className="set-inline-row" style={{ width: '100%', justifyContent: 'flex-end' }}>
            <Button variant="ghost" size="md" onClick={onClose}>
              {t('cancel')}
            </Button>
            <Button variant="default" size="md" onClick={() => run(false)}>
              {t('stStorageStartEmpty')}
            </Button>
            <Button variant="primary" size="md" onClick={() => run(true)}>
              {t('stStorageMoveAndRestart')}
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

      {phase === 'confirm' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
          <div className="set-muted">
            {t('stStorageMoveSize', { size: formatBytes(cacheBytes) })}
          </div>
          <div className="set-muted">{t('stStorageOldRemoved')}</div>
          {errorKey && (
            <div className="set-notice" data-tone="bad" style={{ margin: 0 }}>
              <span className="set-notice__icon">
                <AlertCircleIcon size={14} />
              </span>
              <span>{t(errorKey)}</span>
            </div>
          )}
        </div>
      )}

      {phase === 'moving' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
          <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
            <span style={{ fontSize: 12.5 }}>
              {progress && progress.totalFiles > 0
                ? t('stStorageMoveFiles', {
                    files: progress.files,
                    total: progress.totalFiles,
                  })
                : t('stStorageMovePreparing')}
            </span>
            {progress && progress.totalBytes > 0 && (
              <span className="set-muted">
                {formatBytes(progress.bytes)} / {formatBytes(progress.totalBytes)}
              </span>
            )}
          </div>
          <Meter value={ratio} tone="accent" />
          <span className="set-muted">{t('stStorageMoveKeepOpen')}</span>
        </div>
      )}

      {phase === 'restarting' && (
        <div style={{ fontSize: 13, fontWeight: 500 }}>{t('stStorageRestarting')}</div>
      )}
    </Modal>
  );
});
