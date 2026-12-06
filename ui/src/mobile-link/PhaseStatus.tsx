import { memo, type ReactNode } from 'react';
import type { PhonePhase } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  AlertCircleIcon,
  CheckIcon,
  ClockIcon,
  LoaderIcon,
  OpenExternalIcon,
  TriangleAlertIcon,
} from '../ui';

type Tone = 'busy' | 'ok' | 'warn' | 'bad';

const LOOKS: Record<PhonePhase, { tone: Tone; icon: ReactNode; label: MessageKey }> = {
  starting: {
    tone: 'busy',
    icon: <LoaderIcon size={20} className="kc-spin" />,
    label: 'mlPhaseStarting',
  },
  waiting: {
    tone: 'busy',
    icon: <OpenExternalIcon size={19} />,
    label: 'mlPhaseWaiting',
  },
  received: {
    tone: 'busy',
    icon: <LoaderIcon size={20} className="kc-spin" />,
    label: 'mlPhaseReceived',
  },
  completed: {
    tone: 'ok',
    icon: <CheckIcon size={22} />,
    label: 'mlPhaseCompleted',
  },
  mismatch: {
    tone: 'warn',
    icon: <TriangleAlertIcon size={20} />,
    label: 'mlPhaseMismatch',
  },
  failed: {
    tone: 'bad',
    icon: <AlertCircleIcon size={20} />,
    label: 'mlPhaseFailed',
  },
  expired: {
    tone: 'bad',
    icon: <ClockIcon size={20} />,
    label: 'mlPhaseExpired',
  },
};

export const PhaseStatus = memo(function PhaseStatus({
  phase,
  hint,
}: {
  phase: PhonePhase;
  hint?: string;
}) {
  const t = useT();
  const look = LOOKS[phase];

  return (
    <div
      data-ui="mobile-link-status"
      data-tone={look.tone}
      role="status"
      aria-live="polite"
      className="ml-status"
    >
      <span className="ml-status__ring-wrap">
        {phase === 'waiting' && <span aria-hidden="true" className="ml-status__ping" />}
        <span className={`ml-status__orb ml-tone-${look.tone}`}>{look.icon}</span>
      </span>
      <p className="ml-status__label">{t(look.label)}</p>
      {hint && <p className="ml-status__hint">{hint}</p>}
    </div>
  );
});
