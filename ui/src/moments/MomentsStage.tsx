import { memo, useEffect, useRef } from 'react';
import type { MomentCardView, MomentRailDot } from '../core/gen/rpc';
import { MomentCard } from './MomentCard';
import { driveMomentProgress } from './momentClock';
import './MomentsStage.css';

const WHEEL_STEP = 60;
const WHEEL_QUIET_MS = 220;
const WHEEL_LOCK_MS = 320;
const DRAG_START_PX = 6;
const DRAG_COMMIT_PX = 72;
const DRAG_FLICK_SPEED = 0.45;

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
  const stageRef = useRef<HTMLDivElement>(null);
  const cardRef = useRef<HTMLDivElement>(null);
  const cbRef = useRef({ onStep, onToggle });
  cbRef.current = { onStep, onToggle };
  const canRef = useRef({ canPrev, canNext });
  canRef.current = { canPrev, canNext };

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
    let startX = 0;
    let startY = 0;
    let dy = 0;
    let dragging = false;
    let swallowClick = false;
    let swallowTimer: ReturnType<typeof setTimeout> | null = null;
    let exitTimer: ReturnType<typeof setTimeout> | null = null;
    let prevY = 0;
    let prevAt = 0;
    let velocity = 0;
    let pointerType = 'mouse';

    const paint = (offset: number, settle: boolean) => {
      const card = cardRef.current;
      if (!card) return;
      card.style.transition = settle
        ? 'transform 260ms var(--ease-apple), opacity 260ms ease'
        : 'none';
      card.style.transform = offset ? `translate3d(0, ${offset}px, 0)` : '';
      card.style.opacity = offset ? String(1 - Math.min(0.5, Math.abs(offset) / 600)) : '';
    };

    const isNoDrag = (target: EventTarget | null) => {
      const el = target instanceof Element ? target : null;
      return Boolean(
        el?.closest(
          'input,textarea,select,[contenteditable="true"],input[data-no-drag],[data-no-drag]',
        ),
      );
    };

    const onDown = (e: PointerEvent) => {
      if (pointer !== null) return;
      if (e.pointerType === 'mouse' && e.button !== 0) return;
      if (isNoDrag(e.target)) return;
      pointer = e.pointerId;
      pointerType = e.pointerType || 'mouse';
      startX = e.clientX;
      startY = e.clientY;
      dy = 0;
      dragging = false;
      velocity = 0;
      prevY = e.clientY;
      prevAt = performance.now();
    };

    const onMove = (e: PointerEvent) => {
      if (e.pointerId !== pointer) return;
      const dx = e.clientX - startX;
      dy = e.clientY - startY;
      const touch = pointerType === 'touch';
      const startPx = touch ? 5 : DRAG_START_PX;
      if (!dragging) {
        if (Math.abs(dx) > startPx && Math.abs(dx) > Math.abs(dy) * 1.35) {
          pointer = null;
          return;
        }
        if (Math.abs(dy) > startPx && Math.abs(dy) >= Math.abs(dx) * 0.65) {
          dragging = true;
          stage.setPointerCapture(e.pointerId);
          prevY = e.clientY;
          prevAt = performance.now();
        }
      }
      if (!dragging) return;
      e.preventDefault();
      const now = performance.now();
      const dt = Math.max(1, now - prevAt);
      velocity = (e.clientY - prevY) / dt;
      prevY = e.clientY;
      prevAt = now;
      paint(dy * (touch ? 0.82 : 0.6), false);
    };

    const finish = (e: PointerEvent, cancelled: boolean) => {
      if (e.pointerId !== pointer) return;
      pointer = null;
      if (!dragging) return;
      dragging = false;
      if (stage.hasPointerCapture(e.pointerId)) stage.releasePointerCapture(e.pointerId);
      if (cancelled && Math.abs(dy) < 16) {
        paint(0, true);
        return;
      }
      swallowClick = true;
      if (swallowTimer !== null) clearTimeout(swallowTimer);
      swallowTimer = setTimeout(() => {
        swallowClick = false;
        swallowTimer = null;
      }, 320);
      const touch = pointerType === 'touch';
      const commit = touch ? 28 : DRAG_COMMIT_PX;
      const flick = touch ? 0.14 : DRAG_FLICK_SPEED;
      const recent = performance.now() - prevAt < 180;
      const fling = recent && Math.abs(velocity) > flick && Math.abs(dy) > 10;
      // Finger up (dy < 0) moves to the next moment; finger down goes back.
      const signed =
        Math.abs(dy) > commit || fling
          ? Math.abs(dy) > commit
            ? Math.sign(dy)
            : Math.sign(velocity)
          : 0;
      const delta: -1 | 1 = signed > 0 ? -1 : 1;
      const hasTarget =
        signed !== 0 && (delta > 0 ? canRef.current.canNext : canRef.current.canPrev);
      if (!hasTarget) {
        paint(0, true);
        return;
      }
      // Keep the old card moving in the swipe direction and bring the next one from the opposite side.
      const card = cardRef.current;
      const distance = Math.max(stage.clientHeight, window.innerHeight) + 64;
      paint(signed < 0 ? -distance : distance, true);
      if (exitTimer !== null) clearTimeout(exitTimer);
      exitTimer = setTimeout(() => {
        exitTimer = null;
        if (card?.isConnected && cardRef.current === card) paint(0, true);
      }, 420);
      cbRef.current.onStep(delta);
    };

    const onUp = (e: PointerEvent) => finish(e, false);
    const onCancel = (e: PointerEvent) => finish(e, true);

    const onClick = (e: MouseEvent) => {
      if (!swallowClick) return;
      swallowClick = false;
      e.stopPropagation();
      e.preventDefault();
    };

    const onKey = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey || isTyping(e.target)) return;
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
    stage.addEventListener('pointermove', onMove, { passive: false });
    stage.addEventListener('pointerup', onUp);
    stage.addEventListener('pointercancel', onCancel);
    stage.addEventListener('click', onClick, true);
    window.addEventListener('keydown', onKey, true);
    return () => {
      if (swallowTimer !== null) clearTimeout(swallowTimer);
      if (exitTimer !== null) clearTimeout(exitTimer);
      stage.removeEventListener('wheel', onWheel);
      stage.removeEventListener('pointerdown', onDown);
      stage.removeEventListener('pointermove', onMove);
      stage.removeEventListener('pointerup', onUp);
      stage.removeEventListener('pointercancel', onCancel);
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
      <MomentsRail rail={rail} current={current} />
    </div>
  );
});
