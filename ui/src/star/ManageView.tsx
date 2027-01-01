import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PayBindView } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { ChevronRightIcon, ClockIcon, RefreshIcon, Switch, UsersIcon } from '../ui';
import { BindItem } from './BindItem';
import { methodTitleKey, passDate, sourceLabelKey, tierLabelKey } from './format';
import { DiscordCard, ManageAlerts, MemberCard, TenureCard } from './ManageCards';
import { formatRenewalPlan } from './renewalFormat';
import { StarBtn, StarIconTile, StarPanel, StarRow } from './StarPrimitives';
import { PageLink, SeatDots } from './StarWidgets';

const EMPTY_BINDS: PayBindView[] = [];

const RenewalRow = memo(function RenewalRow() {
  const t = useT();
  const loading = useSlice('pay.subscription', (s) => s?.loading ?? false);
  const canceling = useSlice('pay.subscription', (s) => s?.canceling ?? false);
  const status = useSlice('pay.subscription', (s) => s?.status ?? null);
  const renewal = useSlice('pay.subscription', (s) => s?.renewal ?? null);
  const trialActive = useSlice('pay.subscription', (s) => s?.trial?.active ?? null);

  const on = status !== null && status.kind !== 'ends';
  const attention = status?.kind === 'relink' || status?.kind === 'confirm';

  const turnOff = () => {
    if (trialActive) {
      void rpc('pay.ask_trial', { ask: true }).catch(() => {});
    } else if (renewal && !canceling) {
      void rpc('pay.cancel_subscription', { method_id: renewal.method }).catch(() => {});
    }
  };

  return (
    <StarRow
      data-ui="star-autorenew"
      icon={
        <StarIconTile on={on}>
          <RefreshIcon size={16} />
        </StarIconTile>
      }
      title={t('spManageAutoRenew')}
      tone={attention ? 'warn' : 'plain'}
      sub={
        status?.kind === 'renews' ? (
          <span className="sp-tabular">
            {renewal && (
              <>
                {formatRenewalPlan(t, renewal.tier, renewal.plan_id, renewal.period_days)}
                {' · '}
              </>
            )}
            <span className="sp-renew-strong">
              {passDate(status.at)} · {status.charge}
            </span>
            {' · '}
            {t(methodTitleKey(status.method))}
            {' · '}
            <PageLink page="refund">{t('spManageRefund')}</PageLink>
          </span>
        ) : status?.kind === 'relink' ? (
          t('starRelink')
        ) : status?.kind === 'confirm' ? (
          t('starConfirm')
        ) : status?.kind === 'open' ? (
          t(sourceLabelKey(status.category))
        ) : (
          t('spManageAutoRenewOff')
        )
      }
    >
      <Switch
        checked={on}
        disabled={!on || !renewal || canceling || loading}
        label={t('spManageAutoRenew')}
        onChange={turnOff}
      />
    </StarRow>
  );
});

const TrialRow = memo(function TrialRow() {
  const t = useT();
  const trial = useSlice('pay.subscription', (s) => s?.trial?.active ?? null);
  const canceling = useSlice('pay.subscription', (s) => s?.canceling ?? false);
  const asking = useSlice('pay.chooser', (c) => c?.ask_trial ?? false);
  if (!trial) return null;

  return (
    <StarRow
      data-ui="star-trial-row"
      icon={
        <StarIconTile>
          <ClockIcon size={16} />
        </StarIconTile>
      }
      title={t('spTrialUntil', { date: passDate(trial.ends_at) })}
      sub={asking ? t('spTrialCancelConfirm') : undefined}
      tone={asking ? 'bad' : 'plain'}
    >
      {asking && !canceling && (
        <StarBtn
          size="sm"
          tone="quiet"
          onClick={() => void rpc('pay.ask_trial', { ask: false }).catch(() => {})}
        >
          {t('spBindKeep')}
        </StarBtn>
      )}
      <StarBtn
        size="sm"
        tone={asking ? 'bad' : 'quiet'}
        disabled={canceling}
        onClick={() => {
          if (asking) {
            void rpc('pay.cancel_subscription', { method_id: trial.method }).catch(() => {});
          } else {
            void rpc('pay.ask_trial', { ask: true }).catch(() => {});
          }
        }}
      >
        {t('spTrialCancel')}
      </StarBtn>
    </StarRow>
  );
});

const BindList = memo(function BindList() {
  const binds = useSlice('pay.binds', (b) => b?.methods ?? EMPTY_BINDS);
  const removing = useSlice('pay.binds', (b) => b?.removing ?? null);
  const usedMethod = useSlice('pay.subscription', (s) => s?.renewal?.method ?? null);

  return (
    <>
      {binds.map((bind) => (
        <BindItem
          key={bind.method}
          bind={bind}
          used={usedMethod === bind.method}
          removing={removing === bind.method}
          onRemove={() => void rpc('pay.bind_remove', { method_id: bind.method }).catch(() => {})}
          onLink={() => {
            if (bind.flow === 'qr') {
              void rpc('pay.sbp_link_start', {
                method: bind.method,
                trial: false,
                for_checkout: false,
              }).catch(() => {});
            } else {
              void rpc('pay.card_link_start', {
                method: bind.method,
                trial: false,
                for_checkout: false,
              }).catch(() => {});
            }
          }}
        />
      ))}
    </>
  );
});

const SeatsRow = memo(function SeatsRow() {
  const t = useT();
  const owned = useSlice('pay.shared', (s) => s?.owner ?? null);
  if (!owned) return null;

  return (
    <button
      type="button"
      data-ui="star-seats"
      className="sp-seats-row"
      onClick={() => void rpc('pay.set_step', { step: 'plan' }).catch(() => {})}
    >
      <StarIconTile>
        <UsersIcon size={16} />
      </StarIconTile>
      <span className="sp-seats-row__body">
        <span className="sp-seats-row__title">{t(tierLabelKey(owned.tier))}</span>
        <span className="sp-seats-row__sub">
          {t('spSharedSeatsOf', { used: owned.members.length, seats: owned.seats })}
        </span>
      </span>
      <SeatDots used={owned.members.length} total={owned.seats} />
      <span className="sp-seats-row__chev">
        <ChevronRightIcon size={15} />
      </span>
    </button>
  );
});

const PausedRenewalRow = memo(function PausedRenewalRow() {
  const t = useT();
  const paused = useSlice('pay.subscription', (s) => s?.paused_renewal ?? null);
  if (!paused) return null;

  return (
    <StarRow
      data-ui="star-paused-renewal"
      icon={
        <StarIconTile>
          <ClockIcon size={16} />
        </StarIconTile>
      }
      title={t('spPausedRenewalTitle')}
      sub={
        <span className="sp-tabular">
          {formatRenewalPlan(t, paused.tier, paused.plan_id, paused.period_days)}
          {' · '}
          {t('spPausedRenewalSub', { count: paused.remaining_days })}
        </span>
      }
    />
  );
});

export const ManageView = memo(function ManageView() {
  return (
    <ProfileScope id="star-manage">
      <ManageAlerts />
      <MemberCard />
      <TenureCard />
      <StarPanel data-ui="star-manage" pad={false} className="sp-manage-list">
        <RenewalRow />
        <PausedRenewalRow />
        <TrialRow />
        <BindList />
        <SeatsRow />
      </StarPanel>
      <DiscordCard />
    </ProfileScope>
  );
});
