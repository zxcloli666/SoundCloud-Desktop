import { type RefObject, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useReducedMotion } from '../../ui';

const FLIP_EASING = 'cubic-bezier(0.22, 1, 0.36, 1)';

export function useFlipRestack(containerRef: RefObject<HTMLElement | null>, triggerKey: string) {
  const reducedMotion = useReducedMotion();
  const prevRectsRef = useRef<Map<string, DOMRect> | null>(null);
  const lastKeyRef = useRef(triggerKey);
  const activeAnimsRef = useRef<WeakMap<Element, Animation>>(new WeakMap());

  const capture = useCallback(() => {
    if (reducedMotion) {
      prevRectsRef.current = null;
      return;
    }
    const root = containerRef.current;
    if (!root) return;
    const rects = new Map<string, DOMRect>();
    for (const node of root.querySelectorAll<HTMLElement>('[data-sku-id]')) {
      const id = node.dataset.skuId;
      if (id) rects.set(id, node.getBoundingClientRect());
    }
    prevRectsRef.current = rects;
  }, [containerRef, reducedMotion]);

  useLayoutEffect(() => {
    if (lastKeyRef.current === triggerKey) return;
    lastKeyRef.current = triggerKey;

    const prevRects = prevRectsRef.current;
    prevRectsRef.current = null;
    if (reducedMotion || !prevRects || prevRects.size === 0) return;

    const root = containerRef.current;
    if (!root || typeof Element.prototype.animate !== 'function') return;

    const nodes = root.querySelectorAll<HTMLElement>('[data-sku-id]');
    for (const node of nodes) {
      const id = node.dataset.skuId;
      if (!id) continue;
      const running = activeAnimsRef.current.get(node);
      if (running) running.cancel();

      const prev = prevRects.get(id);
      if (prev) {
        const next = node.getBoundingClientRect();
        const dx = prev.left - next.left;
        const dy = prev.top - next.top;
        if (Math.abs(dx) < 0.5 && Math.abs(dy) < 0.5) continue;
        const anim = node.animate(
          [
            { transform: `translate3d(${dx}px, ${dy}px, 0)` },
            { transform: 'translate3d(0, 0, 0)' },
          ],
          { duration: 360, easing: FLIP_EASING },
        );
        activeAnimsRef.current.set(node, anim);
      } else {
        const anim = node.animate(
          [
            { opacity: 0, transform: 'translateY(8px) scale(0.96)' },
            { opacity: 1, transform: 'translateY(0) scale(1)' },
          ],
          { duration: 240, easing: FLIP_EASING },
        );
        activeAnimsRef.current.set(node, anim);
      }
    }
  }, [containerRef, reducedMotion, triggerKey]);

  return capture;
}

export function useGridColumns(
  containerRef: RefObject<HTMLElement | null>,
  minCardWidth: number,
  gap: number,
): number {
  const [cols, setCols] = useState(4);

  useEffect(() => {
    const el = containerRef.current;
    if (!el || typeof ResizeObserver === 'undefined') return;

    const update = (width: number) => {
      if (width <= 0) return;
      const next = Math.max(1, Math.floor((width + gap) / (minCardWidth + gap)));
      setCols((prev) => (prev === next ? prev : next));
    };

    update(el.getBoundingClientRect().width);
    const observer = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (entry) update(entry.contentRect.width);
    });
    observer.observe(el);
    return () => observer.disconnect();
  }, [containerRef, minCardWidth, gap]);

  return cols;
}
