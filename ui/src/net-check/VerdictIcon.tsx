import { memo } from 'react';
import type { Verdict } from '../core/gen/rpc';
import {
  AlertCircleIcon,
  CircleCheckIcon,
  ClockIcon,
  GlobeIcon,
  LoaderIcon,
  LockIcon,
  RadioIcon,
  ShieldAlertIcon,
  TriangleAlertIcon,
  WifiOffIcon,
} from '../ui';

export const VerdictIcon = memo(function VerdictIcon({
  verdict,
  size = 24,
}: {
  verdict: Verdict;
  size?: number;
}) {
  switch (verdict) {
    case 'checking':
      return (
        <span className="nc-tone-muted kc-spin">
          <LoaderIcon size={size} />
        </span>
      );
    case 'ok':
    case 'backup_down':
      return (
        <span className="nc-tone-ok">
          <CircleCheckIcon size={size} />
        </span>
      );
    case 'partial':
      return (
        <span className="nc-tone-warn">
          <TriangleAlertIcon size={size} />
        </span>
      );
    case 'relay_only':
      return (
        <span className="nc-tone-ok">
          <RadioIcon size={size} />
        </span>
      );
    case 'cut':
      return (
        <span className="nc-tone-warn">
          <RadioIcon size={size} />
        </span>
      );
    case 'dns':
      return (
        <span className="nc-tone-warn">
          <GlobeIcon size={size} />
        </span>
      );
    case 'dns_failed':
      return (
        <span className="nc-tone-fail">
          <GlobeIcon size={size} />
        </span>
      );
    case 'reset':
      return (
        <span className="nc-tone-fail">
          <ShieldAlertIcon size={size} />
        </span>
      );
    case 'timeout':
      return (
        <span className="nc-tone-warn">
          <ClockIcon size={size} />
        </span>
      );
    case 'cert':
      return (
        <span className="nc-tone-fail">
          <LockIcon size={size} />
        </span>
      );
    case 'down':
      return (
        <span className="nc-tone-muted">
          <WifiOffIcon size={size} />
        </span>
      );
    case 'offline':
      return (
        <span className="nc-tone-sky">
          <WifiOffIcon size={size} />
        </span>
      );
    default:
      return (
        <span className="nc-tone-muted">
          <AlertCircleIcon size={size} />
        </span>
      );
  }
});
