import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { PayMethodId, PayMethodOption } from '../core/gen/rpc';
import { useT } from '../i18n';
import { RenewRow } from './RenewRow';
import { StarLabel, StarPanel } from './StarPrimitives';
import { MethodChoice } from './StarWidgets';

const EMPTY_METHODS: PayMethodOption[] = [];

function sameMethods(a: PayMethodOption[], b: PayMethodOption[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    const x = a[i];
    const y = b[i];
    if (!x || !y || x.id !== y.id || x.selected !== y.selected) return false;
  }
  return true;
}

export const MethodPanel = memo(function MethodPanel() {
  const t = useT();
  const methods = useSlice('pay.chooser', (c) => c?.methods ?? EMPTY_METHODS, sameMethods);
  const hasPicked = useSlice('pay.chooser', (c) => c?.method_id != null);

  const onPick = useCallback((id: PayMethodId) => {
    void rpc('pay.pick_method', { method_id: id }).catch(() => {});
  }, []);

  return (
    <StarPanel data-ui="star-method" pad={false} className="sp-method-panel">
      <div className="sp-method-panel__head">
        <StarLabel>{t('spHowToPay')}</StarLabel>
      </div>
      <div className="sp-method-grid">
        {methods.map((m) => (
          <MethodChoice key={m.id} id={m.id} on={m.selected} onPick={onPick} />
        ))}
      </div>
      {hasPicked && (
        <div className="sp-method-panel__renew star-in">
          <RenewRow />
        </div>
      )}
    </StarPanel>
  );
});
