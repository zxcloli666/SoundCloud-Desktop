import { memo } from 'react';
import type { RelayRoute, UpstreamState } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { CornerDownRightIcon } from '../ui';

const SERVICE_KEY: Record<string, MessageKey> = {
  api: 'ncSvcApi',
  'api-star': 'ncSvcApiStar',
  stream: 'ncSvcStream',
  storage: 'ncSvcStorage',
  s3: 'ncSvcS3',
  chat: 'ncSvcChat',
};

const STATE_KEY: Record<UpstreamState, MessageKey> = {
  ok: 'ncRouteOk',
  backup: 'ncRouteBackup',
  down: 'ncRouteDown',
};

export const RouteChips = memo(function RouteChips({ route }: { route: RelayRoute }) {
  const t = useT();
  if (route.services.length === 0) return null;

  return (
    <div className="nc-routes">
      <span className="nc-routes__arrow">
        <CornerDownRightIcon size={11} />
      </span>
      {route.services.map(({ service, state, probe }) => {
        const key = SERVICE_KEY[service];
        const name = key ? t(key) : service;
        const ms = probe.ok && probe.ms !== null ? ` · ${t('ncDetailMs', { ms: probe.ms })}` : '';
        const title = `${t(STATE_KEY[state], { name })}${ms}`;
        return (
          <span
            key={service}
            className={`nc-route nc-route--${state}`}
            title={title}
            role="img"
            aria-label={title}
          >
            <span className="nc-route__dot" />
            <span>{name}</span>
          </span>
        );
      })}
    </div>
  );
});
