import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CloseIcon, Modal } from '../ui';
import { HostRows } from './HostRows';
import { ManualSteps } from './ManualSteps';
import { NetCheckActions } from './NetCheckActions';
import { ReferralBanner } from './ReferralBanner';
import { VerdictHeader } from './VerdictHeader';
import './NetCheck.css';
import './NetCheckRows.css';

const NetCheckModalOpen = memo(function NetCheckModalOpen() {
  const t = useT();
  const close = useCallback(() => {
    void rpc('ui.netcheck_close').catch(() => {});
  }, []);

  return (
    <Modal open closeLabel={t('close')} onClose={close} width={520} bare zIndex={95}>
      <div className="nc-shell">
        <button type="button" onClick={close} aria-label={t('close')} className="nc-close">
          <CloseIcon size={14} />
        </button>
        <div className="nc-scroll">
          <VerdictHeader />
          <ReferralBanner />
          <HostRows />
          <ManualSteps />
        </div>
        <div className="nc-foot">
          <NetCheckActions />
        </div>
      </div>
    </Modal>
  );
});

export const NetCheckModal = memo(function NetCheckModal() {
  const open = useSlice('ui.netcheck', (s) => s?.open ?? false);
  if (!open) return null;
  return (
    <ProfileScope id="net-check">
      <NetCheckModalOpen />
    </ProfileScope>
  );
});
