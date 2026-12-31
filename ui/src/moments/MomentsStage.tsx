import { memo, useEffect, useRef } from 'react';
import type { MomentCardView, MomentRailDot } from '../core/gen/rpc';
import { MomentCard } from './MomentCard';
import { driveMomentProgress } from './momentClock';
import { useMomentsGestures } from './useMomentsGestures';
import './MomentsStage.css';

const LiveRailSegment = memo(function LiveRailSegment({
  urn,
  startMs,
  lengthMs,
}: {
  urn: string;
  startMs: number;
  lengthMs: number;
}) {
  const fillRef = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    return driveMomentProgress(urn, startMs, lengthMs, (share) => {
      if (fillRef.current) fillRef.current.style.transform = `scaleY(${share})`;
    });
  }, [urn, startMs, lengthMs]);

  return (
    <span className="mo-rail__live">
      <span ref={fillRef} className="mo-rail__fill" />
    </span>
  );
});

const MomentsRail = memo(function MomentsRail({
  rail,
  current,
}: {
  rail: ReadonlyArray<MomentRailDot>;
  current: MomentCardView;
}) {
  return (
    <nav data-ui="moments-rail" className="mo-rail" aria-hidden="true">
      <div className="mo-rail__dots">
        {rail.map((dot) =>
          dot.state === 'current' ? (
            <LiveRailSegment
              key={dot.urn}
              urn={current.urn}
              startMs={current.start_ms}
              lengthMs={current.length_ms}
            />
          ) : (
            <span
              key={dot.urn}
              className={dot.state === 'past' ? 'mo-rail__dot is-past' : 'mo-rail__dot'}
            />
          ),
        )}
      </div>
    </nav>
  );
});

export const MomentsStage = memo(function MomentsStage({
  current,
  rail,
  direction,
  canPrev,
  canNext,
  onStep,
  onToggle,
}: {
  current: MomentCardView;
  rail: ReadonlyArray<MomentRailDot>;
  direction: number;
  canPrev: boolean;
  canNext: boolean;
  onStep: (delta: -1 | 1) => void;
  onToggle: () => void;
}) {
  const { stageRef, cardRef } = useMomentsGestures({ onStep, onToggle, canPrev, canNext });

  const enterClass =
    direction < 0
      ? 'mo-slide mo-slide--down'
      : direction > 0
        ? 'mo-slide mo-slide--up'
        : 'mo-slide';

  return (
    <div ref={stageRef} data-ui="moments-stage" className="mo-stage">
      <div key={current.urn} className={enterClass}>
        <div ref={cardRef} className="mo-drag-wrap">
          <MomentCard card={current} onToggle={onToggle} />
        </div>
      </div>
      <MomentsRail rail={rail} current={current} />
    </div>
  );
});
