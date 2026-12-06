import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { ChevronLeftIcon, StarIcon } from '../ui';

export const StarHeader = memo(function StarHeader() {
  const t = useT();
  const backStep = useSlice('pay.chooser', (c) => c?.back_step ?? null);

  return (
    <header data-ui="star-header" className="sp-header">
      {backStep ? (
        <button
          type="button"
          aria-label={t('spBack')}
          className="sp-back-btn star-in"
          onClick={() => void rpc('pay.back').catch(() => {})}
        >
          <ChevronLeftIcon size={20} />
        </button>
      ) : (
        <span className="sp-header__star">
          <StarIcon size={20} filled />
        </span>
      )}
      <h1 className="sp-header__title">STAR</h1>
    </header>
  );
});
