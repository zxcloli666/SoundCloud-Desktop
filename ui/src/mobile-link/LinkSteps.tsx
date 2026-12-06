import { memo } from 'react';
import type { PhonePhase } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { CheckIcon } from '../ui';

const STEP_KEYS: readonly MessageKey[] = ['mlStepBrowser', 'mlStepCode', 'mlStepDone'];

export const LinkSteps = memo(function LinkSteps({
  step,
  phase,
}: {
  step: number;
  phase: PhonePhase;
}) {
  const t = useT();
  const broken = phase === 'mismatch' || phase === 'failed' || phase === 'expired';

  return (
    <ol data-ui="mobile-link-steps" className="ml-steps">
      {STEP_KEYS.map((key, index) => {
        const done = index < step || (index === step && step === 2);
        const dotClass = done
          ? 'ml-steps__dot is-done'
          : index === step && broken
            ? 'ml-steps__dot is-broken'
            : index === step
              ? 'ml-steps__dot is-active'
              : 'ml-steps__dot';
        return (
          <li
            key={key}
            aria-current={index === step ? 'step' : undefined}
            className="ml-steps__item"
          >
            <span className={dotClass}>{done ? <CheckIcon size={11} /> : index + 1}</span>
            <span className={index <= step ? 'ml-steps__label is-lit' : 'ml-steps__label'}>
              {t(key)}
            </span>
            {index < STEP_KEYS.length - 1 && (
              <span
                aria-hidden="true"
                className={index < step ? 'ml-steps__line is-done' : 'ml-steps__line'}
              />
            )}
          </li>
        );
      })}
    </ol>
  );
});
