import { memo, useEffect, useRef } from 'react';
import type { MomentCardView, MomentPeekView, MomentRailDot } from '../core/gen/rpc';
import { useT } from '../i18n';
import { ChevronDownIcon, ChevronUpIcon, imageProxyUrl, SafeImg } from '../ui';
import { MomentCard } from './MomentCard';
import { driveMomentProgress } from './momentClock';
import './MomentsStage.css';

const WHEEL_STEP = 60;
const WHEEL_QUIET_MS = 220;
const WHEEL_LOCK_MS = 320;
const DRAG_START_PX = 8;
const DRAG_COMMIT_PX = 90;
const DRAG_FLICK_SPEED = 0.6;

function isTyping(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null;
  if (!el?.closest) return false;
  return Boolean(
    el.closest('input,textarea,select,[contenteditable="true"],[role="dialog"],[role="menu"]'),
  );
}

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
  return (
    <nav data-ui="moments-rail" className="mo-rail">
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
  const stageRef = useRef<HTMLDivElement>(null);
  const cardRef = useRef<HTMLDivElement>(null);
  const cbRef = useRef({ onStep, onToggle });
  cbRef.current = { onStep, onToggle };

  useEffect(() => {
    const stage = stageRef.current;
    if (!stage) return;

    let wheelSum = 0;
    let lastWheel = 0;
    let lockedUntil = 0;
    let holding = false;

    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const now = performance.now();
      const quiet = now - lastWheel > WHEEL_QUIET_MS;
      lastWheel = now;
      if (holding) {
        if (!quiet || now < lockedUntil) return;
        holding = false;
      }
      if (quiet) wheelSum = 0;
      wheelSum += Math.abs(e.deltaY) >= Math.abs(e.deltaX) ? e.deltaY : 0;
      if (Math.abs(wheelSum) < WHEEL_STEP) return;
      cbRef.current.onStep(wheelSum > 0 ? 1 : -1);
      wheelSum = 0;
      holding = true;
      lockedUntil = now + WHEEL_LOCK_MS;
    };

    let pointer: number | null = null;
    let startY = 0;
    let startAt = 0;
    let dy = 0;
    let dragging = false;
    let swallowClick = false;

    const paint = (offset: number, settle: boolean) => {
      const card = cardRef.current;
      if (!card) return;
      card.style.transition = settle
        ? 'transform 260ms var(--ease-apple), opacity 260ms ease'
        : 'none';
      card.style.transform = offset ? `translate3d(0, ${offset}px, 0)` : '';
      card.style.opacity = offset ? String(1 - Math.min(0.5, Math.abs(offset) / 600)) : '';
    };

    const onDown = (e: PointerEvent) => {
      if (e.button !== 0 || (e.target as HTMLElement).closest('a,input,[data-no-drag]')) return;
      pointer = e.pointerId;
      startY = e.clientY;
      startAt = performance.now();
      dy = 0;
      dragging = false;
    };

    const onMove = (e: PointerEvent) => {
      if (e.pointerId !== pointer) return;
      dy = e.clientY - startY;
      if (!dragging && Math.abs(dy) > DRAG_START_PX) {
        dragging = true;
        stage.setPointerCapture(e.pointerId);
      }
      if (dragging) paint(dy * 0.55, false);
    };

    const onUp = (e: PointerEvent) => {
      if (e.pointerId !== pointer) return;
      pointer = null;
      if (!dragging) return;
      dragging = false;
      swallowClick = true;
      paint(0, true);
      const speed = Math.abs(dy) / Math.max(1, performance.now() - startAt);
      if (Math.abs(dy) > DRAG_COMMIT_PX || speed > DRAG_FLICK_SPEED) {
        cbRef.current.onStep(dy < 0 ? 1 : -1);
      }
    };

    const onClick = (e: MouseEvent) => {
      if (!swallowClick) return;
      swallowClick = false;
      e.stopPropagation();
      e.preventDefault();
    };

    const onKey = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey || isTyping(e.target)) return;
      if (e.target instanceof Element && e.target.closest('.mo-top')) return;
      if (e.code === 'ArrowDown' || e.code === 'PageDown' || e.code === 'KeyJ') {
        e.preventDefault();
        e.stopPropagation();
        cbRef.current.onStep(1);
      } else if (e.code === 'ArrowUp' || e.code === 'PageUp') {
        e.preventDefault();
        e.stopPropagation();
        cbRef.current.onStep(-1);
      } else if ((e.code === 'Space' || e.code === 'KeyK') && !e.repeat) {
        e.preventDefault();
        e.stopPropagation();
        cbRef.current.onToggle();
      }
    };

    stage.addEventListener('wheel', onWheel, { passive: false });
    stage.addEventListener('pointerdown', onDown);
    stage.addEventListener('pointermove', onMove);
    stage.addEventListener('pointerup', onUp);
    stage.addEventListener('pointercancel', onUp);
    stage.addEventListener('click', onClick, true);
    window.addEventListener('keydown', onKey, true);
    return () => {
      stage.removeEventListener('wheel', onWheel);
      stage.removeEventListener('pointerdown', onDown);
      stage.removeEventListener('pointermove', onMove);
      stage.removeEventListener('pointerup', onUp);
      stage.removeEventListener('pointercancel', onUp);
      stage.removeEventListener('click', onClick, true);
      window.removeEventListener('keydown', onKey, true);
    };
  }, []);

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
