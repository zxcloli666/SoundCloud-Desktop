import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { PayBindFlow, PayMethodId } from '../core/gen/rpc';
import { useT } from '../i18n';
import { trialRefusalKey } from './format';
import { AccentSpinner, StarBtn, StarTitle } from './StarPrimitives';
import { MethodChoice } from './StarWidgets';

export const TrialPane = memo(function TrialPane() {
  const t = useT();
  const loading = useSlice('pay.subscription', (s) => Boolean(s?.loading && !s.loaded));
  const trial = useSlice('pay.subscription', (s) => s?.trial ?? null);
  const method = useSlice('pay.chooser', (c) => c?.trial_method ?? null);
  const amount = useSlice('pay.chooser', (c) => c?.trial_amount_text ?? '');
  const blocked = useSlice('pay.chooser', (c) => c?.trial_blocked ?? null);
  const methods = useSlice('pay.plans', (p) => p?.methods ?? []);

  const pickTrial = useCallback((id: PayMethodId) => {
    void rpc('pay.pick_trial_method', { method_id: id }).catch(() => {});
  }, []);

  if (!trial && loading) return <AccentSpinner />;

  if (blocked || !trial || !trial.available || !method) {
    return (
      <div data-ui="star-trial" data-state="blocked">
        <StarTitle sub={t(trialRefusalKey(blocked ?? trial?.reason ?? null))}>
          {t('spTrialTitle')}
        </StarTitle>
        <StarBtn
          tone="primary"
          onClick={() => void rpc('pay.set_step', { step: 'overview' }).catch(() => {})}
        >
          {t('starMomentGetStar')}
        </StarBtn>
      </div>
    );
  }

  const startLink = () => {
    const flow: PayBindFlow = methods.find((m) => m.id === method)?.bind?.flow ?? 'card_form';
    if (flow === 'qr') {
      void rpc('pay.sbp_link_start', { method, trial: true, for_checkout: false }).catch(() => {});
    } else {
      void rpc('pay.card_link_start', { method, trial: true, for_checkout: false }).catch(() => {});
    }
  };

  return (
    <div data-ui="star-trial">
      <StarTitle sub={t('spTrialTerms', { count: trial.days, amount })}>
        {t('spTrialCta', { count: trial.days })}
      </StarTitle>
      <div className="sp-method-grid sp-method-grid--tight">
        {trial.methods.map((id) => (
          <MethodChoice key={id} id={id} on={id === method} onPick={pickTrial} />
        ))}
      </div>
      <div className="sp-trial-act">
        <StarBtn tone="primary" size="lg" act="trial-link" onClick={startLink}>
          {t('spBindLink')}
        </StarBtn>
      </div>
    </div>
  );
});
