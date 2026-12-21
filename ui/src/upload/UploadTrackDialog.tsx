import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { Modal, UploadIcon } from '../ui';
import { UploadForm } from './UploadForm';
import { UploadStatus } from './UploadStatus';

export const UploadTrackDialog = memo(function UploadTrackDialog() {
  const t = useT();
  const open = useSlice('ui.upload_dialog', (d) => d?.open ?? false);
  const activeId = useSlice('ui.upload_dialog', (d) => d?.active_id ?? null);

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
        closeOnBackdrop={activeId !== null}
        width={520}
      >
        {activeId ? (
          <UploadStatus id={activeId} onClose={close} />
        ) : (
          <UploadForm onCancel={close} />
        )}
      </Modal>
    </ProfileScope>
  );
});
