import {
  type PointerEvent as ReactPointerEvent,
  useCallback,
  useLayoutEffect,
  useRef,
} from 'react';
import { shouldBlockDragFromTarget } from '../core/dragGuard';

type Drag = {
  over: (event: PointerEvent) => void;
  end: (event: PointerEvent | null) => void;
};

export function beginReorder(start: ReactPointerEvent, drag: Drag, onStop?: () => void) {
  const { pointerId, clientX, clientY } = start;
  const controller = new AbortController();
  const { signal } = controller;
  let active = false;
  function stop(event: PointerEvent | null) {
    if (signal.aborted) return;
    controller.abort();
    onStop?.();
    if (!active) return;
    if (event) {
      const suppress = (click: MouseEvent) => {
        click.preventDefault();
        click.stopPropagation();
      };
      window.addEventListener('click', suppress, { capture: true, once: true });
      window.setTimeout(() => window.removeEventListener('click', suppress, true), 0);
    }
    drag.end(event);
  }
  const cancel = () => stop(null);
  window.addEventListener(
    'pointermove',
    (e) => {
      if (e.pointerId !== pointerId) return;
      if (!active && Math.hypot(e.clientX - clientX, e.clientY - clientY) < 5) return;
      active = true;
      drag.over(e);
    },
    { signal },
  );
  window.addEventListener(
    'pointerup',
    (e) => {
      if (e.pointerId === pointerId) stop(e);
    },
    { signal },
  );
  window.addEventListener(
    'pointercancel',
    (e) => {
      if (e.pointerId === pointerId) cancel();
    },
    { signal },
  );
  window.addEventListener(
    'keydown',
    (e) => {
      if (e.key === 'Escape') cancel();
    },
    { signal },
  );
  window.addEventListener('blur', cancel, { signal });
  return cancel;
}

export function usePointerReorder() {
  const cancel = useRef<(() => void) | null>(null);
  useLayoutEffect(() => () => cancel.current?.(), []);
  return useCallback((start: ReactPointerEvent, drag: Drag) => {
    if (start.button !== 0 || !start.isPrimary || shouldBlockDragFromTarget(start.target)) return;
    cancel.current?.();
    cancel.current = beginReorder(start, drag, () => {
      cancel.current = null;
    });
  }, []);
}
