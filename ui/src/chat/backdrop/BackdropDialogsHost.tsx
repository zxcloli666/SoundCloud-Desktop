import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { Modal } from '../../ui';
import { BackdropPicker } from './BackdropPicker';
import { ReportBackdrop } from './ReportBackdrop';

export const BackdropDialogsHost = memo(function BackdropDialogsHost() {
  const t = useT();
  const dialog = useSlice('ui.chat_backdrop_dialog', (d) => d);

  const close = useCallback(() => {
    void rpc('ui.chat_backdrop_close').catch(() => {});
  }, []);

  if (!dialog?.kind) return null;

  const isPicker = dialog.kind === 'picker';

  return (
    <Modal
      open
      bare
      width={isPicker ? 520 : 420}
      closeLabel={t(isPicker ? 'chBgDone' : 'chBgCancel')}
      onClose={close}
    >
      {isPicker ? (
        <BackdropPicker view={dialog} onClose={close} />
      ) : (
        <ReportBackdrop view={dialog} onClose={close} />
      )}
    </Modal>
  );
});
