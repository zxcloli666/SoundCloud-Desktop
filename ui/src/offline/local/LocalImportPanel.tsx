import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../../core';
import type { LocalFolder } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import {
  Button,
  CloseIcon,
  FolderIcon,
  FolderInputIcon,
  MusicNoteIcon,
  PlusIcon,
  RefreshIcon,
  useFormatBytes,
} from '../../ui';

const LocalScanBar = memo(function LocalScanBar() {
  const t = useT();
  const scanning = useSlice('local.import', (s) => s?.scanning ?? null);
  if (!scanning) return null;
  const pct = scanning.total > 0 ? Math.min(1, scanning.done / scanning.total) : 0;

  return (
    <ProfileScope id="local-scan-bar">
      <div className="loc-scan">
        <div className="loc-scan__head">
          <span>{t('locScanning')}</span>
          {scanning.total > 0 && (
            <span>
              {scanning.done} / {scanning.total}
            </span>
          )}
        </div>
        <div className="loc-scan__bar">
          <span className="loc-scan__fill" style={{ transform: `scaleX(${pct})` }} />
        </div>
      </div>
    </ProfileScope>
  );
});

const FolderChip = memo(function FolderChip({ folder }: { folder: LocalFolder }) {
  const t = useT();
  const onRemove = useCallback(() => {
    void rpc('local.remove_folder', { id: folder.id }).catch(() => {});
  }, [folder.id]);

  return (
    <span title={folder.label} className="loc-folder">
      <FolderIcon size={12} />
      <span className="loc-folder__lbl">{folder.label}</span>
      <button
        type="button"
        onClick={onRemove}
        title={t('locRemoveFolder')}
        aria-label={t('locRemoveFolder')}
        className="loc-folder__rm"
      >
        <CloseIcon size={10} />
      </button>
    </span>
  );
});

export const LocalImportPanel = memo(function LocalImportPanel({
  count,
  totalBytes,
  folders,
}: {
  count: number;
  totalBytes: number;
  folders: readonly LocalFolder[];
}) {
  const t = useT();
  const formatBytes = useFormatBytes();
  const busy = useSlice('local.import', (s) => s?.scanning != null);

  const onAddFiles = useCallback(() => {
    void rpc('local.pick_files', { title: t('locAddFiles') }).catch(() => {});
  }, [t]);

  const onAddFolder = useCallback(() => {
    void rpc('local.pick_folders', { title: t('locAddFolder') }).catch(() => {});
  }, [t]);

  const onRescan = useCallback(() => {
    void rpc('local.rescan').catch(() => {});
  }, []);

  return (
    <section className="off-panel loc-imp">
      <div className="loc-imp__left">
        <div className="loc-imp__drop">
          <span className="loc-imp__icon">
            <MusicNoteIcon size={22} />
          </span>
          <div>
            <div className="loc-imp__title">{t('locDropTitle')}</div>
            <div className="loc-imp__hint">{t('locDropHint')}</div>
          </div>
        </div>

        <div className="loc-imp__btns">
          <Button
            variant="primary"
            size="md"
            disabled={busy}
            icon={<PlusIcon size={14} />}
            onClick={onAddFiles}
          >
            {t('locAddFiles')}
          </Button>
          <Button
            variant="ghost"
            size="md"
            disabled={busy}
            icon={<FolderInputIcon size={14} />}
            onClick={onAddFolder}
          >
            {t('locAddFolder')}
          </Button>
        </div>
      </div>

      <div className="loc-imp__right">
        <div className="loc-imp__top">
          <div>
            <div className="loc-imp__kicker">{t('locOnDisk')}</div>
            <div className="loc-imp__stat">
              <span className="loc-imp__num">{count}</span>
              <span className="loc-imp__meta">
                {t('locFilesCount')} · {formatBytes(totalBytes)}
              </span>
            </div>
          </div>
          {folders.length > 0 && (
            <Button
              variant="ghost"
              size="sm"
              disabled={busy}
              icon={<RefreshIcon size={12} />}
              onClick={onRescan}
              title={t('locRescanHint')}
            >
              {t('locRescan')}
            </Button>
          )}
        </div>

        {folders.length > 0 ? (
          <div className="loc-imp__folders">
            {folders.map((folder) => (
              <FolderChip key={folder.id} folder={folder} />
            ))}
          </div>
        ) : (
          <p className="loc-imp__empty">{t('locFoldersHint')}</p>
        )}

        <LocalScanBar />
      </div>
    </section>
  );
});
