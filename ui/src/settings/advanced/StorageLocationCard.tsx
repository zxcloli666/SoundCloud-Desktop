import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { StorageRelocateProgressView } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { AlertCircleIcon, FolderIcon, Meter, useFormatBytes } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';
import { StorageRelocateDialog } from './StorageRelocateDialog';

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

const InlineRelocateProgress = memo(function InlineRelocateProgress() {
  const t = useT();
  const formatBytes = useFormatBytes();
  const progress = useSlice('ui.settings_relocate', (r) => r?.progress ?? null, sameProgress);

  return (
    <ProfileScope id="storage-relocate-inline">
      <SettingsBlock>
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
      </SettingsBlock>
    </ProfileScope>
  );
});

export const StorageLocationCard = memo(function StorageLocationCard() {
  const t = useT();
  const path = useSlice('storage.location', (s) => s?.path ?? '');
  const isDefault = useSlice('storage.location', (s) => s?.is_default ?? true);
  const unavailablePath = useSlice('storage.location', (s) => s?.unavailable_path ?? null);
  const relocating = useSlice('storage.location', (s) => s?.relocating ?? false);
  const busy = useSlice('ui.settings_relocate', (r) => r?.busy ?? false);
  const dialogOpen = useSlice('ui.settings_relocate', (r) => r?.open ?? false);
  const forgetting = useSlice('ui.settings_actions', (a) => a?.storage_forgetting ?? false);
  const locked = relocating || busy;

  const forgetUnavailable = () => {
    if (forgetting || locked) return;
    void rpc('ui.settings_forget_storage').catch(() => {});
  };

  return (
    <>
      <ProfileScope id="storage-location-card">
        <SettingsCard
          title={t('stStorageLocTitle')}
          desc={t('stStorageLocDesc')}
          icon={<FolderIcon size={17} />}
          action={
            <SettingsChip tone={!isDefault ? 'accent' : undefined}>
              {!isDefault ? t('stStorageCustom') : t('stStorageDefault')}
            </SettingsChip>
          }
        >
          {unavailablePath && (
            <div className="set-notice">
              <span className="set-notice__icon">
                <AlertCircleIcon size={15} />
              </span>
              <div className="set-notice__body">
                <span className="set-notice__title">{t('stStorageUnavailable')}</span>
                <span>{t('stStorageUnavailableDesc', { path: unavailablePath })}</span>
                <div className="set-inline-row">
                  <SettingsButton
                    tone="accent"
                    label={t('stStorageRestart')}
                    onClick={() => void rpc('app.restart').catch(() => {})}
                  />
                  <SettingsButton
                    tone="quiet"
                    label={t('stStorageForget')}
                    disabled={forgetting || locked}
                    onClick={forgetUnavailable}
                  />
                </div>
              </div>
            </div>
          )}

          <SettingsRow title={t('stStorageLocTitle')} stacked>
            <button
              type="button"
              className="set-path-btn"
              title={path}
              onClick={() => void rpc('storage.open_folder').catch(() => {})}
            >
              <FolderIcon size={15} />
              <span className="set-path-btn__text">
                <bdi>{path}</bdi>
              </span>
            </button>
            <div className="set-inline-row">
              <SettingsButton
                icon={<FolderIcon size={13} />}
                label={t('stStorageLocOpen')}
                onClick={() => void rpc('storage.open_folder').catch(() => {})}
              />
              <SettingsButton
                label={t('stStorageLocChange')}
                disabled={locked}
                onClick={() => void rpc('ui.settings_storage_pick').catch(() => {})}
              />
              {!isDefault && (
                <SettingsButton
                  tone="quiet"
                  label={t('stStorageLocReset')}
                  disabled={locked}
                  onClick={() => void rpc('ui.settings_storage_reset').catch(() => {})}
                />
              )}
            </div>
          </SettingsRow>
          {relocating && !dialogOpen && <InlineRelocateProgress />}
          <SettingsBlock>
            <span className="set-muted">{t('stStorageApplyHint')}</span>
          </SettingsBlock>
        </SettingsCard>
      </ProfileScope>

      <StorageRelocateDialog />
    </>
  );
});
