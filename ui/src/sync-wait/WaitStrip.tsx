import { memo, type ReactNode } from 'react';
import { useSlice } from '../core';
import type { LibrarySyncNotice, WaitKind } from '../core/gen/rpc';
import { useT } from '../i18n';
import { LoaderIcon } from '../ui';
import { HelpLink } from './HelpLink';
import { Lane } from './Lane';
import { StarCta, StarMark } from './StarMark';
import { SHAPE_OF, type WaitScope } from './scope';
import { useLongWait } from './useLongWait';
import { WaitClock } from './WaitClock';
import { WaitProgress } from './WaitProgress';
import './sync-wait.css';

export const WaitStrip = memo(function WaitStrip({
  kind,
  notice,
  scope,
  icon,
  title,
  lead = true,
}: {
  kind: WaitKind;
  notice: LibrarySyncNotice;
  scope: WaitScope;
  icon: ReactNode;
  title: string;
  lead?: boolean;
}) {
  const t = useT();
  const premium = useSlice('auth.session', (s) => s?.premium ?? false);
  const { long, from } = useLongWait(notice.waiting_since, notice.long_at);
  const lane = lead && long && !(premium && kind === 'stalled');
  const hasWait = notice.lane != null && notice.eta_seconds != null;

  return (
    <section
      data-ui="sync-wait"
      data-stage={long ? 'long' : 'calm'}
      data-kind={kind}
      className="sw-strip"
    >
      {lane && <span aria-hidden="true" className="sw-strip__hairline sync-wait-fade" />}
      <div className="sw-strip__lead">
        <span className="sw-strip__ico" aria-hidden="true">
          {icon}
        </span>
        <h3 className="sw-strip__title">{title}</h3>
        <span className="sw-strip__spin">
          <LoaderIcon size={12} className="sw-spin" />
          {long && !hasWait && <WaitClock since={from} className="sw-mono sw-strip__clock" />}
        </span>
        <WaitProgress
          lane={notice.lane}
          ahead={notice.ahead}
          etaSeconds={notice.eta_seconds}
          waitAt={notice.wait_at}
          synced={notice.synced_items}
        />
      </div>
      {lane && (
        <div className="sw-strip__right sync-wait-rise">
          <Lane kind="star" shape={SHAPE_OF[scope]} size="sm" className="sw-strip__lane" />
          <span className="sw-strip__eta">
            <StarMark />
            <span className="sw-mono sw-strip__star-time">{t('syncWaitStarTime')}</span>
          </span>
          {!premium && <StarCta size="sm" />}
        </div>
      )}
      {long && kind === 'stalled' && (
        <span className={lane ? '' : 'sw-strip__help-end'}>
          <HelpLink compact />
        </span>
      )}
    </section>
  );
});
