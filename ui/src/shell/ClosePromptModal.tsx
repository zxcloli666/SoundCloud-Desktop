import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { Button, Modal } from '../ui';
import './ClosePromptModal.css';

export const ClosePromptModal = memo(function ClosePromptModal() {
  const t = useT();
  const open = useSlice('tray.status', (s) => s?.close_prompt_open ?? false);
  const [remember, setRemember] = useState(false);

  useEffect(() => {
    if (open) setRemember(false);
  }, [open]);

  const dismiss = () => {
    void rpc('tray.dismiss_close_prompt').catch(() => {});
  };

  const choose = (action: 'tray' | 'quit') => {
    void rpc('tray.close_prompt_choose', { action, remember }).catch(() => {});
  };

  return (
    <Modal
      open={open}
      title={t('closePromptTitle')}
      subtitle={t('closePromptDesc')}
      closeLabel={t('close')}
      onClose={dismiss}
      footer={
        <div className="sh-close-footer">
          <Button variant="ghost" size="md" onClick={dismiss}>
            {t('cancel')}
          </Button>
          <Button variant="default" size="md" onClick={() => choose('quit')}>
            {t('closePromptQuit')}
          </Button>
          <Button variant="primary" size="md" onClick={() => choose('tray')}>
            {t('closePromptTray')}
          </Button>
        </div>
      }
    >
      <label className="sh-close-check">
        <input type="checkbox" checked={remember} onChange={(e) => setRemember(e.target.checked)} />
        <span>{t('closePromptRemember')}</span>
      </label>
    </Modal>
  );
});
