import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { Button, Modal, OpenExternalIcon } from '../ui';
import './news.css';

export const OpenerOfferModal = memo(function OpenerOfferModal() {
  const t = useT();
  const url = useSlice('opener.offer', (s) => s?.url ?? null);

  const answer = (open: boolean) => {
    void rpc('opener.answer', { open }).catch(() => {});
  };

  return (
    <Modal
      open={url !== null}
      icon={<OpenExternalIcon size={16} />}
      title={t('openerTitle')}
      subtitle={t('openerHint')}
      closeLabel={t('openerCancel')}
      width={440}
      onClose={() => answer(false)}
      footer={
        <div className="opener-foot">
          <Button variant="ghost" size="md" onClick={() => answer(false)}>
            {t('openerCancel')}
          </Button>
          <Button
            variant="primary"
            size="md"
            icon={<OpenExternalIcon size={13} />}
            onClick={() => answer(true)}
          >
            {t('openerOpen')}
          </Button>
        </div>
      }
    >
      {url && <div className="opener-url">{url}</div>}
    </Modal>
  );
});
