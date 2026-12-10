import { type MutableRefObject, useCallback, useEffect, useRef } from 'react';
import { applyMeasuredEntries, type OffsetLayout, syncDomOffsets } from './virtualMath';

export interface MeasureRefs {
  rowsRef: MutableRefObject<readonly string[]>;
  heightsRef: MutableRefObject<Map<string, number>>;
  layoutRef: MutableRefObject<OffsetLayout>;
  scrollerRef: MutableRefObject<HTMLDivElement | null>;
  canvasRef: MutableRefObject<HTMLDivElement | null>;
  atBottomRef: MutableRefObject<boolean>;
  topAnchorKeyRef: MutableRefObject<string | null>;
  programmaticRef: MutableRefObject<boolean>;
}

export function pinBottom(el: HTMLDivElement, programmaticRef: MutableRefObject<boolean>) {
  const top = Math.max(0, el.scrollHeight - el.clientHeight);
  if (Math.abs(el.scrollTop - top) < 1) return;
  programmaticRef.current = true;
  el.scrollTop = top;
}

export function useRowMeasure(refs: MeasureRefs, onMeasured: () => void) {
  const nodesRef = useRef<Map<string, HTMLDivElement>>(new Map());
  const observerRef = useRef<ResizeObserver | null>(null);
  const refsRef = useRef(refs);
  refsRef.current = refs;
  const measuredRef = useRef(onMeasured);
  measuredRef.current = onMeasured;

  useEffect(() => {
    const ro = new ResizeObserver((entries) => {
      const r = refsRef.current;
      const { changed, scrollDelta } = applyMeasuredEntries(
        entries,
        r.rowsRef.current,
        r.heightsRef.current,
        r.atBottomRef.current,
        r.topAnchorKeyRef.current,
      );
      if (!changed) return;
      r.layoutRef.current = syncDomOffsets(
        r.rowsRef.current,
        r.heightsRef.current,
        r.canvasRef.current,
        nodesRef.current,
      );
      const el = r.scrollerRef.current;
      if (el && r.atBottomRef.current) {
        pinBottom(el, r.programmaticRef);
      } else if (el && scrollDelta !== 0) {
        r.programmaticRef.current = true;
        el.scrollTop += scrollDelta;
      }
      measuredRef.current();
    });
    observerRef.current = ro;
    for (const node of nodesRef.current.values()) ro.observe(node);
    return () => {
      ro.disconnect();
      observerRef.current = null;
    };
  }, []);

  return useCallback((key: string, node: HTMLDivElement | null) => {
    const nodes = nodesRef.current;
    const prev = nodes.get(key);
    if (prev && prev !== node) {
      observerRef.current?.unobserve(prev);
      nodes.delete(key);
    }
    if (node && prev !== node) {
      nodes.set(key, node);
      observerRef.current?.observe(node);
    }
  }, []);
}
