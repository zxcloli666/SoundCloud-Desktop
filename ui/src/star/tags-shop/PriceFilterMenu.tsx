import { memo, useRef, useState } from 'react';
import type { PayCurrency } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { ChevronDownIcon, Chip, Menu } from '../../ui';
import { currencySuffix, formatAmount, type PricePreset } from './catalogLogic';
import './tags-shop-price-pop.css';

function parsePriceInput(raw: string): number | null {
  const cleaned = raw.trim().replace(',', '.');
  if (!cleaned) return null;
  const num = Number(cleaned);
  return Number.isFinite(num) && num >= 0 ? num : null;
}

export const PriceFilterMenu = memo(function PriceFilterMenu({
  currency,
  priceMin,
  priceMax,
  presets,
  onChange,
}: {
  currency: PayCurrency;
  priceMin: number | null;
  priceMax: number | null;
  presets: ReadonlyArray<PricePreset>;
  onChange: (min: number | null, max: number | null) => void;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const active = priceMin != null || priceMax != null;

  const label = (() => {
    if (priceMin != null && priceMax != null) {
      return t('shopFilterPriceRange')
        .replace('{min}', formatAmount(priceMin, currency))
        .replace('{max}', formatAmount(priceMax, currency));
    }
    if (priceMax != null) {
      return t('shopFilterPriceUpTo').replace('{max}', formatAmount(priceMax, currency));
    }
    if (priceMin != null) {
      return t('shopFilterPriceFrom').replace('{min}', formatAmount(priceMin, currency));
    }
    return t('shopFilterPrice');
  })();

  return (
    <>
      <Chip
        ref={btnRef}
        className="ts-ctrl-chip"
        label={label}
        trailing={<ChevronDownIcon size={11} />}
        active={active}
        dataUi="tag-shop-price-filter"
        onClick={() => setOpen((v) => !v)}
      />
      <Menu
        open={open}
        anchorRef={btnRef}
        align="start"
        width={248}
        ariaLabel={t('shopFilterPrice')}
        onClose={() => setOpen(false)}
      >
        <div className="ts-price-pop">
          <div className="ts-price-pop__head">
            <span className="ts-price-pop__title">{t('shopFilterPrice')}</span>
            {active && (
              <button
                type="button"
                className="ts-price-pop__clear"
                onClick={() => onChange(null, null)}
              >
                {t('shopFilterReset')}
              </button>
            )}
          </div>

          {presets.length > 0 && (
            <div className="ts-price-pop__presets">
              {presets.map((preset) => {
                const selected = priceMin === preset.min && priceMax === preset.max;
                const presetLabel =
                  preset.max != null
                    ? t('shopFilterPriceUpTo').replace('{max}', formatAmount(preset.max, currency))
                    : t('shopFilterPriceFrom').replace(
                        '{min}',
                        formatAmount(preset.min ?? 0, currency),
                      );
                return (
                  <button
                    key={preset.id}
                    type="button"
                    className={selected ? 'ts-price-preset is-active' : 'ts-price-preset'}
                    onClick={() =>
                      onChange(selected ? null : preset.min, selected ? null : preset.max)
                    }
                  >
                    {presetLabel}
                  </button>
                );
              })}
            </div>
          )}

          <div className="ts-price-pop__inputs">
            <label className="ts-price-input">
              <input
                type="number"
                min={0}
                inputMode="decimal"
                placeholder={t('shopFilterPriceMinPh')}
                value={priceMin ?? ''}
                onChange={(e) => onChange(parsePriceInput(e.target.value), priceMax)}
              />
              <span>{currencySuffix(currency)}</span>
            </label>
            <label className="ts-price-input">
              <input
                type="number"
                min={0}
                inputMode="decimal"
                placeholder={t('shopFilterPriceMaxPh')}
                value={priceMax ?? ''}
                onChange={(e) => onChange(priceMin, parsePriceInput(e.target.value))}
              />
              <span>{currencySuffix(currency)}</span>
            </label>
          </div>
        </div>
      </Menu>
    </>
  );
});
