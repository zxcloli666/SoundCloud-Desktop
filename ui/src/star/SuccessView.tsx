import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PayOrderPromoBonus } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import { CustomTagPill } from '../tags/UserTagBadge';
import { SparklesIcon } from '../ui';
import { GiftTicket } from './GiftsStep';
import { PerkChips } from './PerkChips';
import { StarBtn, StarPanel } from './StarPrimitives';
import { PaidMark } from './StarWidgets';

function promoRarityKey(rarity: string | null): MessageKey | null {
  if (rarity === 'legendary') return 'shopRarityLegendary';
  if (rarity === 'epic') return 'shopRarityEpic';
  if (rarity === 'rare') return 'shopRarityRare';
  if (rarity === 'common') return 'shopRarityCommon';
  return null;
}

const PromoBonusCard = memo(function PromoBonusCard({ bonus }: { bonus: PayOrderPromoBonus }) {
  const t = useT();

  if (bonus.kind === 'tag' && bonus.label) {
    const rarityKey = promoRarityKey(bonus.rarity);
    const caseName = bonus.case_name.trim();
    return (
      <div
        data-ui="star-promo-reward"
        data-rarity={bonus.rarity ?? 'common'}
        className="sp-promo-reward star-in"
      >
        <div className="sp-promo-reward__eyebrow">
          <SparklesIcon size={13} />
          <span>{t('spPromoBonusDroppedTitle')}</span>
        </div>
        <div className="sp-promo-reward__tag">
          <CustomTagPill label={bonus.label} gradient={bonus.gradient} style={bonus.style} />
        </div>
        {(rarityKey || caseName) && (
          <div className="sp-promo-reward__meta">
            {rarityKey && <span className="sp-promo-reward__rarity">{t(rarityKey)}</span>}
            {rarityKey && caseName && <span aria-hidden="true">·</span>}
            {caseName && <span>{caseName}</span>}
          </div>
        )}
        <StarBtn size="sm" onClick={() => navigate('/star?tab=style')}>
          {t('spPromoBonusOpenStyle')}
        </StarBtn>
      </div>
    );
  }

  if (bonus.kind === 'fallback_days' && bonus.fallback_days > 0) {
    return (
      <div data-ui="star-promo-reward" className="sp-promo-fallback star-in">
        <div className="sp-promo-fallback__title">
          <SparklesIcon size={14} />
          <span>{t('spPromoBonusFallbackDays', { days: bonus.fallback_days })}</span>
        </div>
        <p className="sp-promo-fallback__hint">{t('spPromoBonusFallbackHint')}</p>
      </div>
    );
  }

  return null;
});

export const SuccessView = memo(function SuccessView() {
  const t = useT();
  const shared = useSlice('pay.chooser', (c) => (c?.tier ?? 'solo') !== 'solo');
  const giftCode = useSlice('pay.order', (o) =>
    o?.order?.gift && o.order.gift_code ? o.order.gift_code : null,
  );
  const promoBonus = useSlice('pay.order', (o) => o?.order?.promo_bonus ?? null);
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
          {promoBonus && <PromoBonusCard bonus={promoBonus} />}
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
