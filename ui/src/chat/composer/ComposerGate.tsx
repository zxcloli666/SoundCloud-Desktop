import { memo } from 'react';
import type { SendHint } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { BanIcon, ClockIcon, TriangleAlertIcon } from '../../ui';
import { VolumeMuteIcon } from '../threadIcons';

export function isHardGate(hint: SendHint | null | undefined): boolean {
  return (
    hint === 'banned' ||
    hint === 'not_member' ||
    hint === 'blocked' ||
    hint === 'request' ||
    hint === 'paused' ||
    hint === 'muted'
  );
}

export const ComposerGate = memo(function ComposerGate({ hint }: { hint: SendHint }) {
  const t = useT();
  let icon = <TriangleAlertIcon size={15} />;
  let label = t('chErrGeneric');

  switch (hint) {
    case 'banned':
      icon = <BanIcon size={15} />;
      label = t('chPubBannedTitle');
      break;
    case 'not_member':
      icon = <BanIcon size={15} />;
      label = t('chThNotMember');
      break;
    case 'blocked':
      icon = <BanIcon size={15} />;
      label = t('chErrUnavailable');
      break;
    case 'paused':
      icon = <ClockIcon size={15} />;
      label = t('chThCompPaused');
      break;
    case 'muted':
      icon = <VolumeMuteIcon size={15} />;
      label = t('chErrMuted');
      break;
    case 'request':
      return null;
    default:
      break;
  }

  return (
    <div data-ui="chat-composer-gate" data-hint={hint} className="ch-comp-gate">
      {icon}
      <span>{label}</span>
    </div>
  );
});
