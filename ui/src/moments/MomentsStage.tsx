import { memo, useEffect, useRef } from 'react';
import { useMobileUi } from '../core';
import type { MomentCardView, MomentPeekView, MomentRailDot } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ChevronDownIcon, ChevronUpIcon, imageProxyUrl, SafeImg } from '../ui';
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
  canPrev,
  canNext,
  onStep,
}: {
  rail: ReadonlyArray<MomentRailDot>;
  current: MomentCardView;
  canPrev: boolean;
  canNext: boolean;
  onStep: (delta: -1 | 1) => void;
}) {
  const t = useT();
  const mobile = useMobileUi();
  return (
    <nav data-ui="moments-rail" className="mo-rail" aria-hidden={mobile ? 'true' : undefined}>
      {!mobile && (
        <button
          type="button"
          className="mo-rail__btn"
          disabled={!canPrev}
          title={t('moPrev')}
          aria-label={t('moPrev')}
          onClick={() => onStep(-1)}
        >
          <ChevronUpIcon size={17} />
        </button>
      )}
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
      {!mobile && (
        <button
          type="button"
          className="mo-rail__btn"
          disabled={!canNext}
          title={t('moNext')}
          aria-label={t('moNext')}
          onClick={() => onStep(1)}
        >
          <ChevronDownIcon size={17} />
        </button>
      )}
    </nav>
  );
});

const NextPeek = memo(function NextPeek({
  peek,
  onNext,
}: {
  peek: MomentPeekView;
  onNext: () => void;
}) {
  const t = useT();
  const cover = imageProxyUrl(peek.cover_raw, 't67x67');
  return (
    <button type="button" className="mo-peek" title={t('moNext')} onClick={onNext}>
      <SafeImg
        src={cover}
        alt=""
        className="mo-peek__img"
        fallback={<span className="mo-peek__fb" />}
      />
      <span className="mo-peek__title">{peek.title}</span>
      <ChevronDownIcon size={14} />
    </button>
  );
});

export const MomentsStage = memo(function MomentsStage({
  current,
  next,
  rail,
  direction,
  canPrev,
  canNext,
  onStep,
  onToggle,
}: {
  current: MomentCardView;
  next: MomentPeekView | null;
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
      <MomentsRail
        rail={rail}
        current={current}
        canPrev={canPrev}
        canNext={canNext}
        onStep={onStep}
      />
      {next && <NextPeek peek={next} onNext={() => onStep(1)} />}
    </div>
  );
});
