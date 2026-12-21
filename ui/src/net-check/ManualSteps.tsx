import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { CopyLine } from './CopyLine';

export const ManualSteps = memo(function ManualSteps() {
  const t = useT();
  const manual = useSlice('ui.netcheck', (s) => s?.manual ?? null);
  if (!manual) return null;

  return (
    <div className="nc-manual">
      <div className="nc-manual__title">{t('ncManualTitle')}</div>
      <p className="nc-manual__desc">{t(manual.os_windows ? 'ncManualWindows' : 'ncManualUnix')}</p>
      <div className="nc-manual__steps">
        {manual.steps.map((step, index) => (
          <CopyLine
            key={step.text}
            step={index + 1}
            text={step.text}
            action={step.action}
            label={step.action === 'open' ? t('ncManualBrowser', { host: manual.host }) : undefined}
          />
        ))}
      </div>
    </div>
  );
});
