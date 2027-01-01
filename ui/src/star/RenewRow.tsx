import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PayBindView, PayMethodId } from '../core/gen/rpc';
import { useT } from '../i18n';
import { InfoCircleIcon, Switch } from '../ui';
import { BindItem } from './BindItem';
import { passDate } from './format';
import { formatRenewalCadence } from './renewalFormat';

type RenewSnap = {
  available: boolean;
  on: boolean;
  viaBind: boolean;
  canOnce: boolean;
  periodDays: number;
  charge: string;
  nextAt: number | null;
  offerRenews: string | null;
  methodId: PayMethodId | null;
  hasBindFlow: boolean;
  isQrBind: boolean;
  bindLinked: boolean;
};

function sameRenew(a: RenewSnap, b: RenewSnap): boolean {
  return (
    a.available === b.available &&
    a.on === b.on &&
    a.viaBind === b.viaBind &&
    a.canOnce === b.canOnce &&
    a.periodDays === b.periodDays &&
    a.charge === b.charge &&
    a.nextAt === b.nextAt &&
    a.offerRenews === b.offerRenews &&
    a.methodId === b.methodId &&
    a.hasBindFlow === b.hasBindFlow &&
    a.isQrBind === b.isQrBind &&
    a.bindLinked === b.bindLinked
  );
}

const BindNote = memo(function BindNote({
  methodId,
  oneOff,
  isQrBind,
  bindLinked,
  charge,
}: {
  methodId: PayMethodId;
  oneOff: boolean;
  isQrBind: boolean;
  bindLinked: boolean;
  charge: string;
}) {
  const t = useT();
  const bind = useSlice(
    'pay.binds',
    (b): PayBindView | null => b?.methods.find((item) => item.method === methodId) ?? null,
  );
  const removing = useSlice('pay.binds', (b) => b?.removing === methodId);

  const oneOffKey = bindLinked
    ? isQrBind
      ? 'spBindOneOffLinkedQr'
      : 'spBindOneOffLinkedCard'
    : isQrBind
      ? 'spBindOneOffQr'
      : 'spBindOneOffCard';

  return (
    <>
      {oneOff && <p className="sp-renew__oneoff">{t(oneOffKey, { charge })}</p>}
      {bindLinked && bind && (
        <div className="sp-renew__bind">
          <BindItem
            bind={{ ...bind, can_link: false }}
            used={!oneOff}
            removing={removing}
            onRemove={() => void rpc('pay.bind_remove', { method_id: methodId }).catch(() => {})}
          />
        </div>
      )}
    </>
  );
});

export const RenewRow = memo(function RenewRow() {
  const t = useT();
  const snap = useSlice(
    'pay.chooser',
    (c): RenewSnap => {
      const picked = c?.methods.find((m) => m.selected);
      const bindState = c?.bind_state ?? null;
      return {
        available: c?.renew_available ?? false,
        on: c?.recurring ?? false,
        viaBind: c?.via_bind ?? false,
        canOnce: c?.can_once ?? false,
        periodDays: c?.period_days ?? 30,
        charge: c?.amount_text ?? '',
        nextAt: c?.receipt.next_renew_at ?? null,
        offerRenews: c?.offer_id && !c.renew_available ? (c.offer_renews_text ?? null) : null,
        methodId: c?.method_id ?? null,
        hasBindFlow: picked?.bind_flow != null,
        isQrBind: picked?.bind_flow === 'qr',
        bindLinked: bindState === 'linked' || bindState === 'rebind',
      };
    },
    sameRenew,
  );

  const oneOff = snap.viaBind && !snap.on;
  const ownLink = snap.hasBindFlow && snap.canOnce;
  const shown = snap.available || snap.offerRenews !== null;

  let subText: string;
  if (snap.offerRenews !== null) {
    subText = t('starOfferRenews', { price: snap.offerRenews, date: passDate(snap.nextAt) });
  } else if (!snap.available) {
    subText = t('spRenewUnavailable');
  } else if (snap.on) {
    subText = t('spRenewNext', { date: passDate(snap.nextAt), charge: snap.charge });
  } else if (oneOff) {
    subText = t('spRenewOffOnce');
  } else if (ownLink) {
    subText = t('spRenewOnceNote');
  } else {
    subText = formatRenewalCadence(t, snap.periodDays);
  }

  return (
    <div data-ui="star-renew">
      <div className="sp-renew-row">
        <div className={shown ? 'sp-renew-row__copy' : 'sp-renew-row__copy is-muted'}>
          <div className="sp-renew-row__title">
            {t('spRenewTitle')}
            {snap.available && (
              <span title={t('spRenewRefund')} className="sp-renew-row__info">
                <InfoCircleIcon size={13} />
              </span>
            )}
          </div>
          <div className="sp-renew-row__sub sp-tabular">{subText}</div>
        </div>
        <Switch
          checked={snap.on}
          disabled={!snap.available}
          label={t('spRenewTitle')}
          onChange={(renew) => void rpc('pay.set_renew', { renew }).catch(() => {})}
        />
      </div>
      {snap.viaBind && snap.hasBindFlow && snap.methodId && (
        <BindNote
          methodId={snap.methodId}
          oneOff={oneOff}
          isQrBind={snap.isQrBind}
          bindLinked={snap.bindLinked}
          charge={snap.charge}
        />
      )}
    </div>
  );
});
