import { memo, useEffect, useRef } from 'react';
import { rpc } from '../core';
import { formatTime } from '../ui';
import { driveMomentProgress } from './momentClock';

function releasePointer(target: Element | null | undefined, pointerId: number | undefined) {
  if (pointerId === undefined || !target?.hasPointerCapture?.(pointerId)) return;
  target.releasePointerCapture?.(pointerId);
}

export const MomentWave = memo(function MomentWave({
  urn,
  startMs,
  lengthMs,
  bars,
}: {
  urn: string;
  startMs: number;
  lengthMs: number;
  bars: ReadonlyArray<number>;
}) {
  const rootRef = useRef<HTMLDivElement>(null);
  const clockRef = useRef<HTMLSpanElement>(null);
  const scrubRef = useRef(false);
  const gestureRef = useRef<{
    pointerId: number;
    startX: number;
    startY: number;
    active: boolean;
  } | null>(null);

  useEffect(() => {
    return driveMomentProgress(urn, startMs, lengthMs, (share) => {
      if (scrubRef.current) return;
      rootRef.current?.style.setProperty('--sw-progress', `${share * 100}%`);
      if (clockRef.current) {
        clockRef.current.textContent = formatTime((share * lengthMs) / 1000);
      }
    });
  }, [urn, startMs, lengthMs]);

  useEffect(() => {
    return () => {
      scrubRef.current = false;
      const gesture = gestureRef.current;
      gestureRef.current = null;
      if (gesture?.active) releasePointer(rootRef.current, gesture.pointerId);
    };
  }, []);

  const seekAt = (event: React.PointerEvent<HTMLDivElement>, commit = false) => {
    const box = event.currentTarget.getBoundingClientRect();
    const share =
      box.width > 0 ? Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) : 0;
    rootRef.current?.style.setProperty('--sw-progress', `${share * 100}%`);
    if (clockRef.current) {
      clockRef.current.textContent = formatTime((share * lengthMs) / 1000);
    }
    scrubRef.current = !commit;
    if (commit) void rpc('ui.moments_seek', { share }).catch(() => {});
  };

  return (
    <div className="mo-wave-wrap">
      <div
        ref={rootRef}
        data-ui="moment-wave"
        role="slider"
        tabIndex={-1}
        aria-valuemin={0}
        aria-valuemax={Math.round(lengthMs / 1000)}
        aria-valuenow={0}
        onPointerDown={(event) => {
          if (event.pointerType === 'mouse' && event.button !== 0) return;
          gestureRef.current = {
            pointerId: event.pointerId,
            startX: event.clientX,
            startY: event.clientY,
            active: false,
          };
        }}
        onPointerMove={(event) => {
          const gesture = gestureRef.current;
          if (!gesture || gesture.pointerId !== event.pointerId) return;
          const dx = event.clientX - gesture.startX;
          const dy = event.clientY - gesture.startY;
          if (!gesture.active) {
            if (Math.abs(dx) > 8 && Math.abs(dx) > Math.abs(dy) * 1.15) {
              gesture.active = true;
              event.currentTarget.setPointerCapture(event.pointerId);
            } else if (Math.abs(dy) > 8 && Math.abs(dy) > Math.abs(dx)) {
              gestureRef.current = null;
              return;
            } else {
              return;
            }
          }
          event.preventDefault();
          event.stopPropagation();
          seekAt(event);
        }}
        onPointerUp={(event) => {
          const gesture = gestureRef.current;
          if (!gesture || gesture.pointerId !== event.pointerId) return;
          gestureRef.current = null;
          const dx = event.clientX - gesture.startX;
          const dy = event.clientY - gesture.startY;
          if (gesture.active) {
            event.preventDefault();
            event.stopPropagation();
            seekAt(event, true);
            return;
          }
          if (Math.abs(dx) < 8 && Math.abs(dy) < 8) seekAt(event, true);
        }}
        onPointerCancel={(event) => {
          const gesture = gestureRef.current;
          gestureRef.current = null;
          if (gesture && gesture.pointerId === event.pointerId && gesture.active) {
            releasePointer(event.currentTarget, event.pointerId);
          }
          scrubRef.current = false;
        }}
        className="mo-wave"
      >
        <div className="mo-wave__layer mo-wave__layer--muted">
          {bars.map((v, i) => (
            <span
              key={i}
              className="mo-wave__bar"
              style={{ height: `${Math.max(12, v * 100)}%` }}
            />
          ))}
        </div>
        <div className="mo-wave__layer mo-wave__layer--accent">
          {bars.map((v, i) => (
            <span
              key={i}
              className="mo-wave__bar"
              style={{ height: `${Math.max(12, v * 100)}%` }}
            />
          ))}
        </div>
      </div>
      <div className="mo-wave__times">
        <span>
          <span ref={clockRef} className="mo-wave__now">
            0:00
          </span>
          <span className="mo-wave__sep">/</span>
          {formatTime(lengthMs / 1000)}
        </span>
        <span>
          {formatTime(startMs / 1000)} - {formatTime((startMs + lengthMs) / 1000)}
        </span>
      </div>
    </div>
  );
});
