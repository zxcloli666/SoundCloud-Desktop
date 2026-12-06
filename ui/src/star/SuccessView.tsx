import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { GiftTicket } from './GiftsStep';
import { PerkChips } from './PerkChips';
import { StarBtn, StarPanel } from './StarPrimitives';
import { PaidMark } from './StarWidgets';

export const SuccessView = memo(function SuccessView() {
  const t = useT();
  const shared = useSlice('pay.chooser', (c) => (c?.tier ?? 'solo') !== 'solo');
  const giftCode = useSlice('pay.order', (o) =>
    o?.order?.gift && o.order.gift_code ? o.order.gift_code : null,
  );
  const periodDays = useSlice('pay.chooser', (c) => {
    const picked = c?.plans.find((p) => p.selected);
    return picked?.period_days ?? 30;
  });

  return (
    <StarPanel data-ui="star-success" className="sp-success">
      <PaidMark />
      <div className="sp-success__title">{t(giftCode ? 'spGiftReady' : 'spSuccessTitle')}</div>
      {giftCode ? (
        <div className="sp-success__gift">
          <GiftTicket code={giftCode} periodDays={periodDays} />
          <p className="sp-success__gift-hint">{t('spGiftHowTo')}</p>
        </div>
      ) : (
        <>
          <p className="sp-success__sub">{t('spSuccessSub')}</p>
          <div className="sp-success__perks">
            <PerkChips lit center />
          </div>
        </>
      )}
      <div className="sp-success__acts">
        <StarBtn tone="primary" act="music" onClick={() => navigate('/home')}>
          {t('spBackToMusic')}
        </StarBtn>
        {giftCode ? (
          <StarBtn onClick={() => void rpc('pay.set_step', { step: 'gifts' }).catch(() => {})}>
            {t('spGiftMine')}
          </StarBtn>
        ) : (
          <StarBtn onClick={() => void rpc('pay.set_step', { step: 'manage' }).catch(() => {})}>
            {t('spManagePass')}
          </StarBtn>
        )}
        {!giftCode && shared && (
          <StarBtn onClick={() => void rpc('pay.set_step', { step: 'plan' }).catch(() => {})}>
            {t('spSharedInviteMembers')}
          </StarBtn>
        )}
      </div>
    </StarPanel>
  );
});
