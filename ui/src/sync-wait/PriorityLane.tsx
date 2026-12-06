import { memo } from 'react';
import { useT } from '../i18n';
import { Lane } from './Lane';
import { StarMark } from './StarMark';
import type { WaitShape } from './scope';
import './sync-wait.css';

export const PriorityLane = memo(function PriorityLane({ shape }: { shape: WaitShape }) {
  const t = useT();
  return (
    <div className="sw-priority sync-wait-rise">
      <StarMark className="sw-priority__mark" />
      <Lane kind="star" shape={shape} size="sm" className="sw-priority__lane" />
      <span className="sw-priority__eta">{t('syncWaitStarTime')}</span>
    </div>
  );
});
