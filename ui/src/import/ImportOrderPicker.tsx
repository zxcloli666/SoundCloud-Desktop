import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { YmImportOrder } from '../core/gen/rpc';
import { useT } from '../i18n';

const ORDERS: ReadonlyArray<{ value: YmImportOrder; label: 'impOrderNewest' | 'impOrderOldest' }> =
  [
    { value: 'newest', label: 'impOrderNewest' },
    { value: 'oldest', label: 'impOrderOldest' },
  ];

export const ImportOrderPicker = memo(function ImportOrderPicker({
  disabled,
}: {
  disabled: boolean;
}) {
  const t = useT();
  const order = useSlice('settings.core', (s) => s?.ym_import_order ?? 'newest');

  return (
    <div className="imp-order">
      <div className="imp-order__row">
        <p className="imp-order__label">{t('impOrderLabel')}</p>
        <div role="radiogroup" aria-label={t('impOrderLabel')} className="imp-seg">
          {ORDERS.map(({ value, label }) => (
            <button
              key={value}
              type="button"
              role="radio"
              aria-checked={order === value}
              disabled={disabled}
              onClick={() => void rpc('settings.patch', { ym_import_order: value }).catch(() => {})}
              className={order === value ? 'imp-seg__opt is-on' : 'imp-seg__opt'}
            >
              {t(label)}
            </button>
          ))}
        </div>
      </div>
      <p className="imp-hint">{t('impOrderHint')}</p>
    </div>
  );
});
