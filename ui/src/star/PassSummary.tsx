import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../core';
import type { PayStarStatus, PayStep } from '../core/gen/rpc';
import { APP_LINKS } from '../core/links';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { ChevronRightIcon, OpenExternalIcon, PlusIcon, UsersIcon } from '../ui';
import { methodTitleKey, passDate, sourceLabelKey } from './format';
import { formatRenewalPlan } from './renewalFormat';
import { StarBadge } from './StarBadge';
import { GiftIcon, KeyRoundIcon } from './StarIcons';

const RING_R = 52;
const RING_C = 2 * Math.PI * RING_R;

function statusColor(status: PayStarStatus | null): string {
  if (status?.kind === 'relink') return 'rgb(var(--bad))';
  if (status?.kind === 'confirm') return 'rgb(var(--warn))';
  if (status?.kind === 'ends' && status.level === 'urgent') return 'rgb(var(--bad))';
  if (status?.kind === 'ends' && status.level === 'soon') return 'rgb(var(--warn))';
  return 'rgb(var(--ok))';
}

const ACTIONS: ReadonlyArray<{
  id: string;
  label: MessageKey;
  step: PayStep;
  icon: ReactNode;
}> = [
  { id: 'extend', label: 'spManageExtend', step: 'overview', icon: <PlusIcon size={16} /> },
  { id: 'redeem', label: 'spManageRedeem', step: 'redeem', icon: <KeyRoundIcon size={16} /> },
  { id: 'gifts', label: 'spGiftCta', step: 'gifts', icon: <GiftIcon size={16} /> },
  { id: 'invite', label: 'spInviteCta', step: 'invite', icon: <UsersIcon size={16} /> },
];

export const PassSummary = memo(function PassSummary() {
  const t = useT();
  const username = useSlice('auth.session', (s) => s?.user?.username ?? null);
  const sub = useSlice('pay.subscription', (s) => s);
  const status = sub?.status ?? null;
  const tier = sub?.tenure?.tier ?? 0;
  const source = sub?.primary_source ?? null;
  const endsAt = source?.ends_at ?? sub?.premium_until ?? 0;
  const days = sub?.days_left ?? 0;
  const color = statusColor(status);

  let head = passDate(endsAt);
  let subLine = '';
  if (status) {
    switch (status.kind) {
      case 'renews': {
        head = passDate(status.at);
        const planLabel = sub?.renewal
          ? formatRenewalPlan(t, sub.renewal.tier, sub.renewal.plan_id, sub.renewal.period_days)
          : null;
        subLine = planLabel
          ? `${planLabel} · ${status.charge} · ${t(methodTitleKey(status.method))}`
          : `${status.charge} · ${t(methodTitleKey(status.method))}`;
        break;
      }
      case 'relink':
        head = t('starRelink');
        subLine = passDate(status.at);
        break;
      case 'confirm':
        head = t('starConfirmPay');
        subLine = `${status.charge} · ${passDate(status.at)}`;
        break;
      case 'open':
        head = t('spStarActive');
        subLine = t(sourceLabelKey(status.category));
        break;
      case 'ends':
        head = passDate(status.at);
        subLine = t('starMomentExpiryLeft', { count: status.days });
        break;
    }
  }

  return (
    <ProfileScope id="star-pass-summary">
      <aside data-ui="star-pass-summary" className="sp-pass-summary">
        <div className="sp-receipt__head">
          <StarBadge size="lg" tier={tier} />
          <span className="sp-receipt__user">{username ? `@${username}` : t('spGuestHandle')}</span>
        </div>

        <div className="sp-pass-summary__mid">
          <div className="sp-pass-ring">
            <svg viewBox="0 0 124 124" className="sp-ring-svg" aria-hidden="true">
              <circle
                cx="62"
                cy="62"
                r={RING_R}
                fill="none"
                stroke="rgb(var(--ink) / 0.08)"
                strokeWidth="8"
              />
              <circle
                cx="62"
                cy="62"
                r={RING_R}
                fill="none"
                stroke={color}
                strokeWidth="8"
                strokeLinecap="round"
                strokeDasharray={RING_C}
                strokeDashoffset={RING_C * (1 - Math.min(1, Math.max(0.03, days / 30)))}
                className="sp-ring-progress"
              />
            </svg>
            <span className="sp-pass-ring__inner">
              <span className="sp-pass-ring__days sp-tabular">{days}</span>
              <span className="sp-pass-ring__unit">{t('spInviteDaysUnit')}</span>
            </span>
          </div>

          <div className="sp-pass-summary__copy">
            <div className="sp-pass-summary__head">
              <span className="sp-pass-summary__dot" style={{ background: color }} />
              <span className="sp-pass-summary__title sp-tabular">{head}</span>
            </div>
            {subLine && <div className="sp-pass-summary__sub sp-tabular">{subLine}</div>}
            {source && status?.kind !== 'open' && (
              <div className="sp-pass-summary__source">
                {t('spManageSource')}: {t(sourceLabelKey(source.category))}
              </div>
            )}
          </div>
        </div>

        <div className="sp-pass-summary__acts">
          {ACTIONS.map((act) => (
            <button
              key={act.id}
              type="button"
              data-star-act={act.id}
              className="sp-summary-act"
              onClick={() => {
                if (act.step === 'overview') {
                  void rpc('pay.set_recipient', { recipient: 'self_pass' }).catch(() => {});
                }
                void rpc('pay.set_step', { step: act.step }).catch(() => {});
              }}
            >
              <span className="sp-accent-text">{act.icon}</span>
              <span className="sp-summary-act__label">{t(act.label)}</span>
              <span className="sp-summary-act__chev">
                <ChevronRightIcon size={15} />
              </span>
            </button>
          ))}
          <button
            type="button"
            data-star-act="portal"
            className="sp-summary-act sp-summary-act--portal"
            onClick={() => void rpc('opener.open_url', { url: APP_LINKS.portal }).catch(() => {})}
          >
            <OpenExternalIcon size={14} />
            <span className="sp-summary-act__label">{t('spPortalLink')}</span>
            <span className="sp-summary-act__chev">
              <ChevronRightIcon size={15} />
            </span>
          </button>
        </div>
      </aside>
    </ProfileScope>
  );
});
