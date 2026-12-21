import { memo } from 'react';
import { useSlice } from '../core';
import type { WaitKind } from '../core/gen/rpc';
import { useT } from '../i18n';
import { LoaderIcon } from '../ui';
import { HelpLink } from './HelpLink';
import { Lane } from './Lane';
import { StarCta, StarMark } from './StarMark';
import { SHAPE_OF, type WaitScope } from './scope';
import { WaitChips } from './WaitChips';
import { WaitClock } from './WaitClock';
import './sync-wait.css';

export const WaitCard = memo(function WaitCard({
  kind,
  scope,
  since,
  note,
}: {
  kind: WaitKind;
  scope: WaitScope;
  since: number;
  note: string;
}) {
  const t = useT();
  const perf = useSlice('themes.look', (v) => v?.perf_mode ?? 'beauty');
  const shape = SHAPE_OF[scope];

  return (
    <div data-ui="sync-wait" data-stage="long" data-kind={kind} className="sw-card">
      <div
        aria-hidden="true"
        className={
          perf === 'light' ? 'sw-card__bg is-solid sync-wait-fade' : 'sw-card__bg sync-wait-fade'
        }
      >
        {perf === 'beauty' && <span className="sw-card__bloom" />}
        <span className="sw-card__hairline" />
      </div>

      <div className="sw-card__body sync-wait-rise">
        <div className="sw-card__head">
          <div>
            <div className="sw-card__kicker">
              <LoaderIcon size={11} className="sw-spin" />
              <span>{t('syncWaitQueued')}</span>
            </div>
            <WaitClock since={since} className="sw-card__clock" />
          </div>
          <WaitChips scope={scope} />
        </div>

        <div className="sw-card__lanes">
          <span className="sw-card__lane-label">{t('syncWaitFree')}</span>
          <Lane kind="free" shape={shape} size="md" />
          <span className="sw-card__lane-eta">{t('syncWaitFreeTime')}</span>
          <StarMark className="sw-card__star-mark" />
          <Lane kind="star" shape={shape} size="md" />
          <span className="sw-card__lane-eta is-star">{t('syncWaitStarTime')}</span>
        </div>

        <div className="sw-card__cta">
          <StarCta size="md" />
        </div>

        {kind === 'stalled' && (
          <div className="sw-card__stalled">
            <p className="sw-card__note">{note}</p>
            <HelpLink />
          </div>
        )}
      </div>
    </div>
  );
});
