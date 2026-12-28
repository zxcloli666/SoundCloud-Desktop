import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { monthsPlanKey } from './format';
import { openStar } from './openStar';
import { GiftIcon } from './StarIcons';
import { StarBtn, StarTitle } from './StarPrimitives';
import { CopyBtn } from './StarWidgets';

export const GiftTicket = memo(function GiftTicket({
  code,
  periodDays,
  redeemed = false,
}: {
  code: string;
  periodDays: number;
  redeemed?: boolean;
}) {
  const t = useT();
  const months = Math.max(1, Math.round(periodDays / 30));

  return (
    <div
      data-ui="star-gift-ticket"
      data-redeemed={redeemed ? 'true' : undefined}
      className={redeemed ? 'sp-gift-ticket is-redeemed' : 'sp-gift-ticket'}
    >
      <div className="sp-gift-ticket__stub">
        <span className="sp-accent-text">
          <GiftIcon size={18} />
        </span>
        <span className="sp-gift-ticket__term">{t(monthsPlanKey(months))}</span>
      </div>
      <div className="sp-gift-ticket__body">
        <span className={redeemed ? 'sp-gift-ticket__code is-redeemed' : 'sp-gift-ticket__code'}>
          {code}
        </span>
        {redeemed ? (
          <span className="sp-gift-ticket__done">{t('spGiftRedeemed')}</span>
        ) : (
          <CopyBtn
            text={t('spGiftShareText', { code })}
            label={t('spGiftCopy')}
            tone="ghost"
            size="sm"
          />
        )}
      </div>
    </div>
  );
});

export const GiftsStep = memo(function GiftsStep() {
  const t = useT();
  const loading = useSlice('pay.growth', (g) => g?.gifts_loading ?? false);
  const gifts = useSlice('pay.growth', (g) => g?.gifts ?? []);

  const giftMore = () => {
    void rpc('pay.set_tier', { tier: 'solo' }).catch(() => {});
    void rpc('pay.set_recipient', { recipient: 'gift' }).catch(() => {});
    void rpc('pay.set_step', { step: 'overview' }).catch(() => {});
  };

  return (
    <div data-ui="star-gifts">
      <div className="sgb-cta-banner">
        <div>
          <strong style={{ fontSize: 13.5, display: 'block' }}>STAR BOX</strong>
          <span className="sgb-plan-btn__sub">{t('gbBannerSub')}</span>
        </div>
        <StarBtn tone="primary" size="sm" onClick={() => openStar({ tab: 'gift' })}>
          <GiftIcon size={13} />
          {t('gbBannerBtn')}
        </StarBtn>
      </div>
      <StarTitle sub={gifts.length > 0 ? t('spGiftHowTo') : undefined}>{t('spGiftMine')}</StarTitle>
      {loading && gifts.length === 0 ? (
        <div className="sp-gift-list">
          {[0, 1].map((i) => (
            <div key={i} className="sp-gift-skel" />
          ))}
        </div>
      ) : gifts.length === 0 ? (
        <div className="sp-gift-empty">
          <span className="sp-gift-empty__icon">
            <GiftIcon size={22} />
          </span>
          <p className="sp-gift-empty__text">{t('spGiftNone')}</p>
        </div>
      ) : (
        <div className="sp-gift-list">
          {gifts.map((g) => (
            <GiftTicket
              key={g.order_id}
              code={g.code}
              periodDays={g.period_days}
              redeemed={g.redeemed}
            />
          ))}
        </div>
      )}
      <div className="sp-gift-more">
        <StarBtn tone="primary" act="gift-more" onClick={giftMore}>
          <GiftIcon size={15} />
          {t('spGiftAnother')}
        </StarBtn>
      </div>
    </div>
  );
});
