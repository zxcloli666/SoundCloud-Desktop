import { memo } from 'react';
import type { HostVerdict } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';

const LABEL: Record<HostVerdict, MessageKey> = {
  up: 'hsRemoteUp',
  down: 'hsRemoteDown',
  unknown: 'hsRemoteUnknown',
};

export const RemoteCheck = memo(function RemoteCheck({ verdict }: { verdict: HostVerdict }) {
  const t = useT();
  return (
    <div className={`hs-remote hs-remote--${verdict}`}>
      <span className="hs-remote__dot-wrap">
        {verdict !== 'unknown' && <span className="hs-remote__ping" aria-hidden="true" />}
        <span className="hs-remote__dot" />
      </span>
      <span className="hs-remote__label">{t(LABEL[verdict])}</span>
    </div>
  );
});
