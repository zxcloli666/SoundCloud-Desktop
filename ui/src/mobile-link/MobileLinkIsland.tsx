import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PhonePhase } from '../core/gen/rpc';
import { useT } from '../i18n';
import { LoaderIcon } from '../ui';

function isFinal(phase: PhonePhase): boolean {
  return phase === 'completed' || phase === 'mismatch' || phase === 'failed' || phase === 'expired';
}

export const MobileLinkIsland = memo(function MobileLinkIsland() {
  const t = useT();
  const visible = useSlice('link.phone', (s) =>
    Boolean(s?.active && !isFinal(s.phase) && !s.dialog_open),
  );
  const minutes = useSlice('link.phone', (s) => s?.minutes ?? 0);

  if (!visible) return null;

  return (
    <div className="ml-island-wrap">
      <button
        type="button"
        data-ui="mobile-link-island"
        onClick={() => void rpc('link.phone_open').catch(() => {})}
        className="ml-island"
      >
        <LoaderIcon size={14} className="ml-island__spin" />
        <span className="ml-island__title">{t('mlStateWaiting')}</span>
        <span className="ml-island__sub">{t('mlHintMinutes', { count: minutes })}</span>
      </button>
    </div>
  );
});
