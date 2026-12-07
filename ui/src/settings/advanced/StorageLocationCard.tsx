import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { AlertCircleIcon, FolderIcon } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';
import { StorageRelocateDialog } from './StorageRelocateDialog';

type PendingRelocate = {
  target: string | null;
  displayTarget: string;
};

export const StorageLocationCard = memo(function StorageLocationCard() {
  const t = useT();
  const loc = useSlice('storage.location', (s) => s);
  const cacheBytes = useSlice(
    'ui.settings_storage',
    (s) => (s?.audioBytes ?? 0) + (s?.likedBytes ?? 0),
  );
  const [pending, setPending] = useState<PendingRelocate | null>(null);
  const forgetting = useSlice('ui.settings_actions', (a) => a?.storageForgetting ?? false);

  const pickFolder = () => {
    void rpc('storage.pick_folder', null)
      .then((folder) => {
        if (!folder) return;
        setPending({ target: folder.targetPath, displayTarget: folder.targetPath });
      })
      .catch(() => {});
  };

  const forgetUnavailable = () => {
    if (forgetting) return;
    void rpc('ui.settings_forget_storage').catch(() => {});
  };

  return (
    <>
      <SettingsCard
        title={t('stStorageLocTitle')}
        desc={t('stStorageLocDesc')}
        icon={<FolderIcon size={17} />}
        action={
          <SettingsChip tone={loc?.isDefault === false ? 'accent' : undefined}>
            {loc?.isDefault === false ? t('stStorageCustom') : t('stStorageDefault')}
          </SettingsChip>
        }
      >
        {loc?.unavailablePath && (
          <div className="set-notice">
            <span className="set-notice__icon">
              <AlertCircleIcon size={15} />
            </span>
            <div className="set-notice__body">
              <span className="set-notice__title">{t('stStorageUnavailable')}</span>
              <span>{t('stStorageUnavailableDesc', { path: loc.unavailablePath })}</span>
              <div className="set-inline-row">
                <SettingsButton
                  tone="accent"
                  label={t('stStorageRestart')}
                  onClick={() => void rpc('app.restart').catch(() => {})}
                />
                <SettingsButton
                  tone="quiet"
                  label={t('stStorageForget')}
                  disabled={forgetting}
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
            title={loc?.path ?? ''}
            onClick={() => void rpc('storage.open_folder').catch(() => {})}
          >
            <FolderIcon size={15} />
            <span className="set-path-btn__text">
              <bdi>{loc?.path ?? ''}</bdi>
            </span>
          </button>
          <div className="set-inline-row">
            <SettingsButton
              icon={<FolderIcon size={13} />}
              label={t('stStorageLocOpen')}
              onClick={() => void rpc('storage.open_folder').catch(() => {})}
            />
            <SettingsButton label={t('stStorageLocChange')} onClick={pickFolder} />
            {loc?.isDefault === false && (
              <SettingsButton
                tone="quiet"
                label={t('stStorageLocReset')}
                onClick={() => setPending({ target: null, displayTarget: loc.defaultPath })}
              />
            )}
          </div>
        </SettingsRow>
        <SettingsBlock>
          <span className="set-muted">{t('stStorageApplyHint')}</span>
        </SettingsBlock>
      </SettingsCard>

      <StorageRelocateDialog
        open={pending !== null}
        fromPath={loc?.path ?? ''}
        target={pending?.target ?? null}
        displayTarget={pending?.displayTarget ?? ''}
        cacheBytes={cacheBytes}
        onClose={() => setPending(null)}
      />
    </>
  );
});
