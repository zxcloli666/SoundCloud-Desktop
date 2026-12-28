import { memo, type ReactNode, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, selectPluralKey, useLang, useT } from '../i18n';
import { Avatar, imageProxyUrl, SafeImg, TriangleAlertIcon } from '../ui';
import { methodTitleKey, passDate, tierLabelKey } from './format';
import { StarBadge } from './StarBadge';
import { DiscordMarkIcon } from './StarIcons';
import { StarBtn, StarPanel } from './StarPrimitives';

const SOON_DAYS = 7;
const TENURE_R = 28;
const TENURE_C = 2 * Math.PI * TENURE_R;
const TENURE_TIER_KEYS: ReadonlyArray<MessageKey> = [
  'starTenureTier0',
  'starTenureTier1',
  'starTenureTier2',
  'starTenureTier3',
];

function tenureTierKey(tier: number): MessageKey {
  return TENURE_TIER_KEYS[Math.min(3, Math.max(0, tier))] ?? 'starTenureTier0';
}

const StarAlert = memo(function StarAlert({
  'data-ui': ui,
  tone,
  title,
  sub,
  bar,
  children,
}: {
  'data-ui': string;
  tone: 'warn' | 'bad';
  title: ReactNode;
  sub?: ReactNode;
  bar?: number;
  children?: ReactNode;
}) {
  return (
    <div data-ui={ui} data-tone={tone} className={`sp-alert sp-alert--${tone}`}>
      <span className="sp-alert__icon">
        <TriangleAlertIcon size={18} />
      </span>
      <div className="sp-alert__body">
        <div className="sp-alert__title">{title}</div>
        {sub && <div className="sp-alert__sub sp-tabular">{sub}</div>}
      </div>
      {children && <div className="sp-alert__end">{children}</div>}
      {bar !== undefined && (
        <span
          className="sp-alert__bar"
          style={{ transform: `scaleX(${Math.min(1, Math.max(0.04, bar))})` }}
        />
      )}
    </div>
  );
});

export const ManageAlerts = memo(function ManageAlerts() {
  const t = useT();
  const status = useSlice('pay.subscription', (s) => s?.status ?? null);
  const paying = useSlice('pay.chooser', (c) => c?.paying ?? false);

  if (status?.kind === 'relink') {
    const plan = status.continue_plan;
    const sub =
      plan?.mode === 'bind_zero'
        ? plan.amount_text
          ? t('spContinuePaidBindSub', {
              price: plan.amount_text,
              date: passDate(plan.preserve_until),
            })
          : t('spContinueZeroSub', { date: passDate(plan.preserve_until) })
        : plan?.mode === 'prepay_extend'
          ? t('spContinuePrepaySub', { date: passDate(plan.preserve_until) })
          : plan?.mode === 'choose_method'
            ? t('spContinueChooseSub', { date: passDate(plan.preserve_until) })
            : `${t(methodTitleKey(status.method))} · ${passDate(status.at)}`;
    return (
      <StarAlert data-ui="star-relink-continue" tone="bad" title={t('starRelink')} sub={sub}>
        <StarBtn
          tone="primary"
          size="sm"
          disabled={paying}
          onClick={() => void rpc('pay.continue_subscription', { method_id: null }).catch(() => {})}
        >
          {t('spContinueSubscription')}
        </StarBtn>
      </StarAlert>
    );
  }

  if (status?.kind === 'confirm') {
    return (
      <StarAlert
        data-ui="star-confirm-renewal"
        tone="warn"
        title={t('spConfirmRenewal')}
        sub={`${t(methodTitleKey(status.method))} · ${status.charge} · ${passDate(status.at)}`}
      >
        <StarBtn
          tone="primary"
          size="sm"
          disabled={paying}
          onClick={() => void rpc('pay.confirm_renewal').catch(() => {})}
        >
          {t('spConfirmCta')}
        </StarBtn>
      </StarAlert>
    );
  }

  if (status?.kind === 'ends' && status.level !== 'calm' && status.can_extend) {
    return (
      <StarAlert
        data-ui="star-expiring"
        tone={status.level === 'urgent' ? 'bad' : 'warn'}
        title={t('starMomentExpiryLeft', { count: status.days })}
        bar={status.days / SOON_DAYS}
      >
        <StarBtn
          tone="primary"
          size="sm"
          onClick={() => {
            void rpc('pay.set_recipient', { recipient: 'self_pass' }).catch(() => {});
            void rpc('pay.set_step', { step: 'overview' }).catch(() => {});
          }}
        >
          {t(status.trial ? 'starMomentGetStar' : 'spManageExtend')}
        </StarBtn>
      </StarAlert>
    );
  }

  return null;
});

export const MemberCard = memo(function MemberCard() {
  const t = useT();
  const plan = useSlice('pay.shared', (s) => s?.member_of ?? null);
  const memberDaysLeft = useSlice('pay.shared', (s) => s?.member_days_left ?? 0);
  const busy = useSlice('pay.shared', (s) => s?.busy ?? false);
  const owner = useSlice('ui.star_users', (u) =>
    plan ? (u?.users[plan.owner_sc_user_id] ?? null) : null,
  );
  const [asking, setAsking] = useState(false);

  if (!plan) return null;

  return (
    <StarPanel data-ui="star-member">
      <div className="sp-member-row">
        <Avatar src={owner?.avatar_url} alt={owner?.username ?? plan.owner_sc_user_id} size={40} />
        <div className="sp-member-row__body">
          <div className="sp-member-row__title">
            {t('spSharedMemberFrom', {
              name: owner?.username ?? '…',
              tier: t(tierLabelKey(plan.tier)),
            })}
          </div>
          <div className="sp-member-row__sub sp-tabular">
            {t('spSharedMemberSub', { date: passDate(plan.ends_at) })} ·{' '}
            {t('spDaysLeft', { count: memberDaysLeft })}
          </div>
        </div>
        {!asking && (
          <StarBtn size="sm" onClick={() => setAsking(true)}>
            {t('spSharedMemberLeave')}
          </StarBtn>
        )}
      </div>
      {asking && (
        <div className="sp-member-ask star-in">
          <span className="sp-member-ask__text">{t('spSharedMemberLeaveAsk')}</span>
          <StarBtn size="sm" tone="quiet" onClick={() => setAsking(false)}>
            {t('spSharedMemberLeaveNo')}
          </StarBtn>
          <StarBtn
            size="sm"
            tone="bad"
            disabled={busy}
            onClick={() => void rpc('pay.shared_leave').catch(() => {})}
          >
            {t('spSharedMemberLeaveYes')}
          </StarBtn>
        </div>
      )}
    </StarPanel>
  );
});

export const TenureCard = memo(function TenureCard() {
  const t = useT();
  const lang = useLang();
  const tenure = useSlice('pay.subscription', (s) => s?.tenure ?? null);
  if (!tenure) return null;

  const maxed = tenure.next_tier === null;
  const stroke = maxed ? '#fcd34d' : 'var(--color-accent)';
  const monthsKey = selectPluralKey(
    lang,
    tenure.months,
    'starTenureMonthsOne',
    'starTenureMonthsFew',
    'starTenureMonths',
  );

  return (
    <StarPanel data-ui="star-tenure" className="sp-tenure">
      <div className="sp-tenure__ring">
        <svg viewBox="0 0 68 68" className="sp-ring-svg" aria-hidden="true">
          <circle
            cx="34"
            cy="34"
            r={TENURE_R}
            fill="none"
            stroke="rgb(var(--ink) / 0.08)"
            strokeWidth="6"
          />
          <circle
            cx="34"
            cy="34"
            r={TENURE_R}
            fill="none"
            stroke={stroke}
            strokeWidth="6"
            strokeLinecap="round"
            strokeDasharray={TENURE_C}
            strokeDashoffset={
              TENURE_C * (1 - Math.min(1, Math.max(0.02, tenure.ring_permille / 1000)))
            }
            className="sp-ring-progress"
          />
        </svg>
        <span className="sp-tenure__num sp-tabular">{tenure.months}</span>
      </div>
      <div className="sp-tenure__body">
        <div className="sp-label sp-label--inline">{t('spTenureTitle')}</div>
        <div className="sp-tenure__months">{t(monthsKey, { count: tenure.months })}</div>
        <div className="sp-tenure__next">
          {maxed
            ? t(tenureTierKey(tenure.tier))
            : t('spTenureNext', {
                count: tenure.months_to_next,
                tier: t(tenureTierKey(tenure.next_tier ?? 0)),
              })}
        </div>
      </div>
      <div className="sp-tenure__badges">
        <StarBadge size="lg" tier={tenure.tier} />
        {tenure.next_tier !== null && (
          <span className="sp-tenure__arrow">
            <span aria-hidden="true">→</span>
            <StarBadge size="sm" tier={tenure.next_tier} />
          </span>
        )}
      </div>
    </StarPanel>
  );
});

function discordInitials(name: string): string {
  const trimmed = name.trim();
  if (!trimmed) return '?';
  const parts = trimmed.split(/\s+/);
  const first = parts[0]?.[0];
  const second = parts[1]?.[0];
  if (first && second) return `${first}${second}`.toUpperCase();
  return trimmed.slice(0, 2).toUpperCase();
}

export const DiscordCard = memo(function DiscordCard() {
  const t = useT();
  const discord = useSlice('pay.discord', (d) => d);
  const account = useSlice('auth.account', (a) => a);
  const provPhase = useSlice('login.provider', (p) => p?.phase ?? 'idle');
  const provName = useSlice('login.provider', (p) => p?.provider ?? null);
  const provMode = useSlice('login.provider', (p) => p?.mode ?? null);
  const accountLoaded = account?.loaded ?? false;
  const prevProvPhase = useRef(provPhase);

  useEffect(() => {
    if (!accountLoaded) {
      void rpc('auth.account_refresh').catch(() => {});
    }
  }, [accountLoaded]);

  useEffect(() => {
    const prev = prevProvPhase.current;
    prevProvPhase.current = provPhase;
    if (prev !== 'done' && provPhase === 'done' && provName === 'discord' && provMode === 'link') {
      void rpc('pay.refresh_subscription').catch(() => {});
    }
  }, [provPhase, provName, provMode]);

  const accountDiscord = account?.providers.find((item) => item.provider === 'discord') ?? null;
  const payLinked = discord?.linked ?? false;
  const linked = payLinked || accountDiscord !== null;
  const pending = provName === 'discord' && (provPhase === 'starting' || provPhase === 'waiting');

  const name = payLinked
    ? discord?.name || t('spDiscordMember')
    : accountDiscord
      ? accountDiscord.display_name || accountDiscord.username || t('spDiscordMember')
      : '';
  const rawUsername = payLinked ? discord?.username : accountDiscord?.username;
  const username = rawUsername ? rawUsername.replace(/^@/, '') : null;
  const initials = payLinked ? discord?.initials || '?' : discordInitials(name);

  return (
    <StarPanel data-ui="star-discord" className="sp-discord">
      <span className="sp-discord__avatar">
        {linked ? (
          <>
            <span className="sp-discord__initials">{initials}</span>
            {payLinked && (
              <SafeImg
                src={imageProxyUrl(discord?.avatar_url)}
                alt=""
                loading="lazy"
                decoding="async"
                className="sp-discord__img"
              />
            )}
          </>
        ) : (
          <DiscordMarkIcon size={18} />
        )}
      </span>
      <div className="sp-discord__body">
        <div className="sp-discord__eyebrow">
          {linked && <DiscordMarkIcon size={14} />}
          {t('spDiscordLabel')}
        </div>
        {linked ? (
          <>
            <div className="sp-discord__name">{name}</div>
            {username && <div className="sp-discord__sub">@{username}</div>}
          </>
        ) : (
          <>
            <div className="sp-discord__name">{t('spDiscordUnlinked')}</div>
            <div className="sp-discord__sub">{t('spDiscordLinkHint')}</div>
          </>
        )}
      </div>
      {linked ? (
        payLinked &&
        (discord?.booster || discord?.star_role) && (
          <div className="sp-discord__chips">
            {discord.booster && <span className="sp-discord-chip">{t('spDiscordBooster')}</span>}
            {discord.star_role && <span className="sp-discord-chip">{t('spDiscordStarRole')}</span>}
          </div>
        )
      ) : (
        <StarBtn
          tone="primary"
          size="sm"
          act="discord-connect"
          disabled={pending}
          onClick={() =>
            void rpc('login.start_provider', { provider: 'discord', mode: 'link' }).catch(() => {})
          }
        >
          {pending ? t('auSigningIn') : t('accProviderConnect')}
        </StarBtn>
      )}
    </StarPanel>
  );
});
