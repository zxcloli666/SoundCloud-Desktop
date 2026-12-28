import {
  type PointerEvent as ReactPointerEvent,
  type RefObject,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';
import { startVisibleRaf } from '../core';

const THRESHOLD_PX = 5;
const EDGE_PX = 48;
const MAX_SCROLL_PX = 14;
const BLOCKED_CONTROL_SELECTOR =
  'button, a, input, textarea, select, [role="slider"], [data-no-drag]';

export type ListDropTarget = {
  index: number;
  indicatorY: number;
};

export function resolveListDropTarget(
  localY: number,
  itemCount: number,
  rowHeight: number,
  gap: number,
  fromIndex: number,
): ListDropTarget | null {
  if (itemCount <= 1 || fromIndex < 0 || fromIndex >= itemCount) return null;
  const stride = rowHeight + gap;
  if (stride <= 0) return null;
  const index = Math.max(0, Math.min(itemCount - 1, Math.floor(localY / stride)));
  const rawY = index > fromIndex ? index * stride + rowHeight + gap / 2 : index * stride - gap / 2;
  return {
    index,
    indicatorY: Math.max(0, rawY),
  };
}

export function shouldStartListDrag(target: EventTarget | null, rowEl: Element): boolean {
  const el =
    target instanceof Element ? target : target instanceof Node ? target.parentElement : null;
  if (!el) return false;
  const control = el.closest(BLOCKED_CONTROL_SELECTOR);
  if (control && control !== rowEl && rowEl.contains(control)) {
    return false;
  }
  return true;
}

export type UseListReorderOptions = {
  enabled: boolean;
  itemCount: number;
  rowHeight: number;
  gap?: number;
  onReorder: (from: number, to: number) => void;
};

export type UseListReorderResult = {
  innerRef: RefObject<HTMLDivElement | null>;
  lineRef: RefObject<HTMLDivElement | null>;
  draggingIndex: number | null;
  onRowPointerDown: (index: number, event: ReactPointerEvent<HTMLElement>) => void;
};

export function useListReorder({
  enabled,
  itemCount,
  rowHeight,
  gap = 0,
  onReorder,
}: UseListReorderOptions): UseListReorderResult {
  const innerRef = useRef<HTMLDivElement | null>(null);
  const lineRef = useRef<HTMLDivElement | null>(null);
  const [draggingIndex, setDraggingIndex] = useState<number | null>(null);
  const cleanupRef = useRef<(() => void) | null>(null);

  const stateRef = useRef({ enabled, itemCount, rowHeight, gap, onReorder });
  stateRef.current = { enabled, itemCount, rowHeight, gap, onReorder };

  useEffect(() => () => cleanupRef.current?.(), []);

  const onRowPointerDown = useCallback((index: number, event: ReactPointerEvent<HTMLElement>) => {
    if (!stateRef.current.enabled || event.button !== 0) return;
    if (!shouldStartListDrag(event.target, event.currentTarget)) return;

    cleanupRef.current?.();

    const startX = event.clientX;
    const startY = event.clientY;
    let clientY = startY;
    let active = false;
    let target: ListDropTarget | null = null;
    let stopScroll: (() => void) | null = null;
    const prevCursor = document.body.style.cursor;

    const paint = () => {
      const inner = innerRef.current;
      const line = lineRef.current;
      if (!inner) return;
      const { itemCount: count, rowHeight: height, gap: rowGap } = stateRef.current;
      const rect = inner.getBoundingClientRect();
      target = resolveListDropTarget(clientY - rect.top, count, height, rowGap, index);
      if (line) {
        if (target && target.index !== index) {
          line.style.transform = `translate3d(0, ${target.indicatorY}px, 0)`;
          line.style.opacity = '1';
        } else {
          line.style.opacity = '0';
        }
      }
    };

    const begin = () => {
      active = true;
      setDraggingIndex(index);
      document.body.style.cursor = 'grabbing';
      window.getSelection()?.removeAllRanges();
      paint();

      const inner = innerRef.current;
      const scroller =
        inner?.closest<HTMLElement>('[data-ui="main"], main') ?? inner?.parentElement ?? null;
      if (!scroller) return;

      stopScroll = startVisibleRaf(() => {
        const box = scroller.getBoundingClientRect();
        let delta = 0;
        if (clientY < box.top + EDGE_PX) {
          delta = -Math.ceil(((box.top + EDGE_PX - clientY) / EDGE_PX) * MAX_SCROLL_PX);
        } else if (clientY > box.bottom - EDGE_PX) {
          delta = Math.ceil(((clientY - (box.bottom - EDGE_PX)) / EDGE_PX) * MAX_SCROLL_PX);
        }
        if (delta !== 0) {
          scroller.scrollTop += delta;
          paint();
        }
      });
    };

    const onMove = (e: PointerEvent) => {
      clientY = e.clientY;
      if (!active) {
        const dx = e.clientX - startX;
        const dy = e.clientY - startY;
        if (dx * dx + dy * dy < THRESHOLD_PX * THRESHOLD_PX) return;
        begin();
        return;
      }
      paint();
    };

    const finish = (commit: boolean) => {
      cleanupRef.current?.();
      if (!active) return;

      const blockClick = (ev: MouseEvent) => {
        ev.preventDefault();
        ev.stopPropagation();
      };
      window.addEventListener('click', blockClick, { capture: true, once: true });
      window.setTimeout(
        () => window.removeEventListener('click', blockClick, { capture: true }),
        120,
      );

      const finalTarget = target;
      if (commit && finalTarget && finalTarget.index !== index) {
        stateRef.current.onReorder(index, finalTarget.index);
      }
    };

    const onUp = () => finish(true);
    const onCancel = () => finish(false);
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') finish(false);
    };

    window.addEventListener('pointermove', onMove, { passive: true });
    window.addEventListener('pointerup', onUp);
    window.addEventListener('pointercancel', onCancel);
    window.addEventListener('keydown', onKeyDown);

    cleanupRef.current = () => {
      stopScroll?.();
      stopScroll = null;
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      window.removeEventListener('pointercancel', onCancel);
      window.removeEventListener('keydown', onKeyDown);
      if (lineRef.current) lineRef.current.style.opacity = '0';
      if (active) {
        document.body.style.cursor = prevCursor;
        setDraggingIndex(null);
      }
      cleanupRef.current = null;
    };
  }, []);

  return { innerRef, lineRef, draggingIndex, onRowPointerDown };
}
