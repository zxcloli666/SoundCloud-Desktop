import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { VpnReferralItem } from '../core/gen/rpc';
import { OpenExternalIcon } from '../ui';
import './NetCheckReferral.css';

const EMPTY_REFERRALS: readonly VpnReferralItem[] = [];

export function safeReferralUrl(url: string | null): string | null {
  if (!url?.startsWith('https://')) return null;
  try {
    const parsed = new URL(url);
    return parsed.protocol === 'https:' ? url : null;
  } catch {
    return null;
  }
}

const ReferralChip = memo(function ReferralChip({ item }: { item: VpnReferralItem }) {
  const href = safeReferralUrl(item.url);

  if (href) {
    return (
      <button
        type="button"
        className="nc-referral nc-referral--link"
        data-ui="netcheck-referral"
        title={href}
        onClick={() => void rpc('opener.open_url', { url: href }).catch(() => {})}
      >
        <span className="nc-referral__text">{item.text}</span>
        <span className="nc-referral__icon" aria-hidden="true">
          <OpenExternalIcon size={11} />
        </span>
      </button>
    );
  }

  return (
    <span className="nc-referral" data-ui="netcheck-referral">
      <span className="nc-referral__text">{item.text}</span>
    </span>
  );
});

export const ReferralBanner = memo(function ReferralBanner() {
  const referrals = useSlice('ui.netcheck', (s) => s?.referrals ?? EMPTY_REFERRALS);
  if (referrals.length === 0) return null;

  return (
    <div className="nc-referrals">
      {referrals.map((item) => (
        <ReferralChip key={`${item.text}:${item.url ?? ''}`} item={item} />
      ))}
    </div>
  );
});
