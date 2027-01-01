import { memo, useCallback, useEffect, useState } from 'react';
import { ProviderGlyph } from '../auth/ProviderGlyphs';
import { rpc, useSlice } from '../core';
import type { Visibility } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { SettingsButton } from '../settings/primitives';
import { Modal, UploadIcon } from '../ui';
import { UploadForm } from './UploadForm';
import { UploadStatus } from './UploadStatus';

export const UploadTrackDialog = memo(function UploadTrackDialog() {
  const t = useT();
  const open = useSlice('ui.upload_dialog', (d) => d?.open ?? false);
  const activeId = useSlice('ui.upload_dialog', (d) => d?.active_id ?? null);
  const accountLoaded = useSlice('auth.account', (a) => a?.loaded ?? false);
  const scConnected = useSlice('auth.account', (a) => (a?.loaded ? a.sc_connected : true));
  const [lastSharing, setLastSharing] = useState<Visibility>('public');

  useEffect(() => {
    if (open && !accountLoaded) {
      void rpc('auth.account_refresh').catch(() => {});
    }
  }, [open, accountLoaded]);

  const close = useCallback(() => {
    void rpc('ui.set_upload_open', { open: false }).catch(() => {});
  }, []);

  return (
    <ProfileScope id="upload-dialog">
      <Modal
        open={open}
        icon={<UploadIcon size={17} />}
        title={t('upTitle')}
        subtitle={t('upSubtitle')}
        closeLabel={t('close')}
        onClose={close}
        closeOnBackdrop={activeId !== null || !scConnected}
        width={520}
      >
        {activeId ? (
          <UploadStatus id={activeId} isPublic={lastSharing === 'public'} onClose={close} />
        ) : !scConnected ? (
          <div className="acc-lock-box" data-ui="upload-sc-lock">
            <span className="acc-lock-ic">
              <ProviderGlyph provider="soundcloud" size={24} />
            </span>
            <p className="acc-lock-title">{t('accUploadNeedsScTitle')}</p>
            <p className="acc-lock-desc">{t('accUploadNeedsScDesc')}</p>
            <SettingsButton
              tone="accent"
              label={t('accScConnectBtn')}
              onClick={() => {
                close();
                void rpc('link.connect_soundcloud').catch(() => {});
              }}
            />
          </div>
        ) : (
          <UploadForm onCancel={close} onUploadStart={setLastSharing} />
        )}
      </Modal>
    </ProfileScope>
  );
});
