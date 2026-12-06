import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PayRecipient, PayTierOption } from '../core/gen/rpc';
import { useT } from '../i18n';
import { StarIcon, UserIcon, UsersIcon } from '../ui';
import { tierLabelKey } from './format';
import { GiftIcon } from './StarIcons';
import { StarPanel } from './StarPrimitives';

const EMPTY_TIERS: PayTierOption[] = [];

function sameTiers(a: PayTierOption[], b: PayTierOption[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    const x = a[i];
    const y = b[i];
    if (
      !x ||
      !y ||
      x.id !== y.id ||
      x.people !== y.people ||
      x.each_text !== y.each_text ||
      x.was_text !== y.was_text ||
      x.save_pct !== y.save_pct ||
      x.selected !== y.selected
    ) {
      return false;
    }
  }
  return true;
}

const RecipientSwitch = memo(function RecipientSwitch() {
  const t = useT();
  const solo = useSlice('pay.chooser', (c) => (c?.tier ?? 'solo') === 'solo');
  const recipient = useSlice('pay.chooser', (c) => c?.recipient ?? 'self_pass');
  if (!solo) return null;

  const opts: ReadonlyArray<{
    id: PayRecipient;
    dataId: string;
    label: 'spRecipientSelf' | 'spRecipientGift';
  }> = [
    { id: 'self_pass', dataId: 'self', label: 'spRecipientSelf' },
    { id: 'gift', dataId: 'gift', label: 'spRecipientGift' },
  ];

  return (
    <div className="sp-recipient">
      {opts.map((opt) => {
        const on = recipient === opt.id;
        return (
          <button
            key={opt.id}
            type="button"
            aria-pressed={on}
            data-recipient={opt.dataId}
            className={on ? 'sp-recipient__btn is-on' : 'sp-recipient__btn'}
            onClick={() => void rpc('pay.set_recipient', { recipient: opt.id }).catch(() => {})}
          >
            <span className={on ? 'sp-recipient__icon is-on' : 'sp-recipient__icon'}>
              {opt.id === 'self_pass' ? <StarIcon size={12} filled /> : <GiftIcon size={12} />}
            </span>
            {t(opt.label)}
          </button>
        );
      })}
    </div>
  );
});

const TierTiles = memo(function TierTiles() {
  const t = useT();
  const tiers = useSlice('pay.chooser', (c) => c?.tiers ?? EMPTY_TIERS, sameTiers);

  return (
    <div className="sp-tier-grid">
      {tiers.map((opt) => (
        <button
          key={opt.id}
          type="button"
          aria-pressed={opt.selected}
          data-tier={opt.id}
          className={opt.selected ? 'sp-tier-tile is-on' : 'sp-tier-tile'}
          onClick={() => void rpc('pay.set_tier', { tier: opt.id }).catch(() => {})}
        >
          <span className="sp-tier-tile__head">
            <span className={opt.selected ? 'sp-tier-tile__icon is-on' : 'sp-tier-tile__icon'}>
              {opt.people > 1 ? <UsersIcon size={14} /> : <UserIcon size={14} />}
            </span>
            {t(tierLabelKey(opt.id))}
          </span>
          <span className="sp-tier-tile__meta sp-tabular">
            {opt.people > 1 && opt.each_text
              ? t('spTierEach', { price: opt.each_text })
              : opt.was_text
                ? opt.each_text
                : t('spTierPeople', { count: opt.people })}
            {opt.was_text && <s className="sp-tier-tile__was">{opt.was_text}</s>}
            {opt.save_pct > 0 && (
              <span className="sp-tier-tile__save">{t('spTierSave', { pct: opt.save_pct })}</span>
            )}
          </span>
        </button>
      ))}
    </div>
  );
});

export const WhoPanel = memo(function WhoPanel() {
  const t = useT();
  const isMember = useSlice('pay.shared', (s) => s?.role === 'member');

  if (isMember) {
    return (
      <StarPanel data-ui="star-who">
        <p className="sp-member-buy">{t('spSharedMemberBuy')}</p>
      </StarPanel>
    );
  }

  return (
    <StarPanel data-ui="star-who">
      <div className="sp-who-head">
        <span className="sp-label sp-label--inline">{t('spForWhom')}</span>
        <RecipientSwitch />
      </div>
      <TierTiles />
    </StarPanel>
  );
});
