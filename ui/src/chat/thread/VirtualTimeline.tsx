import {
  forwardRef,
  memo,
  type ReactNode,
  useCallback,
  useEffect,
  useImperativeHandle,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { VirtualRow } from './VirtualRow';
import {
  applyMeasuredEntries,
  BOTTOM_SLACK,
  computeOffsets,
  estimateHeight,
  firstMessageKey,
  LOAD_EDGE_PX,
  lowerBound,
  OVERSCAN,
  pickAnchorIndex,
  syncDomOffsets,
  type VirtualTimelineHandle,
  type VisibleRange,
} from './virtualMath';

export type { VirtualTimelineHandle, VisibleRange } from './virtualMath';

interface VirtualTimelineProps {
  rows: readonly string[];
  renderRow: (key: string, index: number) => ReactNode;
  headerSlot?: ReactNode;
  onRangeChange?: (range: VisibleRange) => void;
  onAtBottomChange?: (atBottom: boolean) => void;
  onNearTop?: () => void;
  onNearBottom?: () => void;
  onScrollingChange?: (scrolling: boolean) => void;
}

export const VirtualTimeline = memo(
  forwardRef<VirtualTimelineHandle, VirtualTimelineProps>(function VirtualTimeline(
    {
      rows,
      renderRow,
      headerSlot,
      onRangeChange,
      onAtBottomChange,
      onNearTop,
      onNearBottom,
      onScrollingChange,
    },
    ref,
  ) {
    const scrollerRef = useRef<HTMLDivElement | null>(null);
    const canvasRef = useRef<HTMLDivElement | null>(null);
    const heightsRef = useRef<Map<string, number>>(new Map());
    const nodesRef = useRef<Map<string, HTMLDivElement>>(new Map());
    const observerRef = useRef<ResizeObserver | null>(null);
    const viewportHRef = useRef(600);
    const atBottomRef = useRef(true);
    const pinnedInitialRef = useRef(false);
    const prevFirstMsgRef = useRef<string | null>(null);
    const prevLastKeyRef = useRef<string | null>(null);
    const prevCountRef = useRef(0);
    const topAnchorKeyRef = useRef<string | null>(null);
    const topAnchorDeltaRef = useRef(0);
    const scrollIdleRef = useRef<number | null>(null);
    const scrollingRef = useRef(false);
    const programmaticRef = useRef(false);
    const rafRef = useRef<number | null>(null);

    const [win, setWin] = useState({ start: 0, end: 0 });
    const rowsRef = useRef(rows);
    rowsRef.current = rows;

    const layout = useMemo(() => computeOffsets(rows, heightsRef.current), [rows]);
    const layoutRef = useRef(layout);
    layoutRef.current = layout;

    const computeWindow = useCallback(() => {
      const el = scrollerRef.current;
      const curRows = rowsRef.current;
      const { offsets, total } = layoutRef.current;
      if (!el || curRows.length === 0) {
        setWin((prev) => (prev.start === 0 && prev.end === 0 ? prev : { start: 0, end: 0 }));
        return;
      }
      const st = el.scrollTop;
      const vh = el.clientHeight || viewportHRef.current;
      const firstVis = lowerBound(offsets, Math.max(0, st));
      const lastVis = Math.min(curRows.length - 1, lowerBound(offsets, Math.max(0, st + vh)));
      const start = Math.max(0, firstVis - OVERSCAN);
      const end = Math.min(curRows.length, lastVis + 1 + OVERSCAN);

      const anchorIdx = pickAnchorIndex(curRows, firstVis);
      topAnchorKeyRef.current = curRows[anchorIdx] ?? null;
      topAnchorDeltaRef.current = st - (offsets[anchorIdx] ?? 0);

      const distBottom = Math.max(0, total - (st + vh));
      const nextAtBottom = distBottom <= BOTTOM_SLACK;
      if (nextAtBottom !== atBottomRef.current) {
        atBottomRef.current = nextAtBottom;
        onAtBottomChange?.(nextAtBottom);
      }
      if (st <= LOAD_EDGE_PX) onNearTop?.();
      if (distBottom <= LOAD_EDGE_PX) onNearBottom?.();

      onRangeChange?.({ start, end, firstVisible: firstVis, lastVisible: lastVis });
      setWin((prev) => (prev.start === start && prev.end === end ? prev : { start, end }));
    }, [onAtBottomChange, onNearTop, onNearBottom, onRangeChange]);

    useEffect(() => {
      const el = scrollerRef.current;
      if (!el) return;
      viewportHRef.current = el.clientHeight || 600;
      const ro = new ResizeObserver(() => {
        const next = el.clientHeight;
        if (next > 0 && Math.abs(next - viewportHRef.current) > 1) {
          viewportHRef.current = next;
          computeWindow();
        }
      });
      ro.observe(el);
      return () => ro.disconnect();
    }, [computeWindow]);

    useEffect(() => {
      const ro = new ResizeObserver((entries) => {
        const { changed, scrollDelta } = applyMeasuredEntries(
          entries,
          rowsRef.current,
          heightsRef.current,
          atBottomRef.current,
          topAnchorKeyRef.current,
        );
        if (!changed) return;
        const next = syncDomOffsets(
          rowsRef.current,
          heightsRef.current,
          canvasRef.current,
          nodesRef.current,
        );
        layoutRef.current = next;
        const el = scrollerRef.current;
        if (el) {
          if (atBottomRef.current) {
            programmaticRef.current = true;
            el.scrollTop = Math.max(0, next.total - el.clientHeight);
          } else if (scrollDelta !== 0) {
            programmaticRef.current = true;
            el.scrollTop += scrollDelta;
          }
        }
      });
      observerRef.current = ro;
      for (const node of nodesRef.current.values()) ro.observe(node);
      return () => {
        ro.disconnect();
        observerRef.current = null;
        if (rafRef.current !== null) window.cancelAnimationFrame(rafRef.current);
        if (scrollIdleRef.current !== null) window.clearTimeout(scrollIdleRef.current);
      };
    }, []);

    useLayoutEffect(() => {
      const el = scrollerRef.current;
      if (!el || rows.length === 0) return;

      const setTop = (next: number) => {
        programmaticRef.current = true;
        el.scrollTop = next;
      };
      const cur = layoutRef.current;
      const firstMsg = firstMessageKey(rows);
      const lastKey = rows[rows.length - 1] ?? null;
      if (!pinnedInitialRef.current) {
        pinnedInitialRef.current = true;
        setTop(Math.max(0, cur.total - el.clientHeight));
        atBottomRef.current = true;
        onAtBottomChange?.(true);
      } else if (prevFirstMsgRef.current && firstMsg !== prevFirstMsgRef.current) {
        const anchorKey = topAnchorKeyRef.current ?? prevFirstMsgRef.current;
        const nextIdx = rows.indexOf(anchorKey);
        if (nextIdx > 0) {
          setTop(Math.max(0, (cur.offsets[nextIdx] ?? 0) + topAnchorDeltaRef.current));
        }
      } else if (
        atBottomRef.current &&
        (lastKey !== prevLastKeyRef.current ||
          rows.length > prevCountRef.current ||
          el.scrollTop + el.clientHeight < cur.total)
      ) {
        setTop(Math.max(0, cur.total - el.clientHeight));
      }

      prevFirstMsgRef.current = firstMsg;
      prevLastKeyRef.current = lastKey;
      prevCountRef.current = rows.length;
      computeWindow();
    }, [rows, computeWindow, onAtBottomChange]);

    const onScroll = useCallback(() => {
      if (programmaticRef.current) {
        programmaticRef.current = false;
      } else {
        if (!scrollingRef.current) {
          scrollingRef.current = true;
          onScrollingChange?.(true);
        }
        if (scrollIdleRef.current !== null) window.clearTimeout(scrollIdleRef.current);
        scrollIdleRef.current = window.setTimeout(() => {
          scrollingRef.current = false;
          onScrollingChange?.(false);
        }, 900);
      }

      if (rafRef.current !== null) return;
      rafRef.current = window.requestAnimationFrame(() => {
        rafRef.current = null;
        computeWindow();
      });
    }, [computeWindow, onScrollingChange]);

    useImperativeHandle(
      ref,
      () => ({
        scrollToBottom(smooth = false) {
          const el = scrollerRef.current;
          if (!el) return;
          atBottomRef.current = true;
          onAtBottomChange?.(true);
          programmaticRef.current = true;
          el.scrollTo({
            top: Math.max(0, layoutRef.current.total - el.clientHeight),
            behavior: smooth ? 'smooth' : 'instant',
          });
        },
        scrollToKey(key: string) {
          const el = scrollerRef.current;
          const idx = rowsRef.current.indexOf(key);
          if (!el || idx < 0) return false;
          const off = layoutRef.current.offsets[idx] ?? 0;
          const h = heightsRef.current.get(key) ?? estimateHeight(key);
          programmaticRef.current = true;
          el.scrollTo({ top: Math.max(0, off - (el.clientHeight - h) / 2), behavior: 'smooth' });
          return true;
        },
        isAtBottom: () => atBottomRef.current,
      }),
      [onAtBottomChange],
    );

    const bindNode = useCallback((key: string, node: HTMLDivElement | null) => {
      const prev = nodesRef.current.get(key);
      if (prev && prev !== node) {
        observerRef.current?.unobserve(prev);
        nodesRef.current.delete(key);
      }
      if (node && prev !== node) {
        nodesRef.current.set(key, node);
        observerRef.current?.observe(node);
      }
    }, []);

    const start = Math.min(win.start, rows.length);
    const end = Math.min(Math.max(win.end, start), rows.length);
    const curLayout = layoutRef.current;
    const visibleItems: ReactNode[] = [];
    for (let i = start; i < end; i += 1) {
      const key = rows[i];
      if (!key) continue;
      visibleItems.push(
        <VirtualRow
          key={key}
          rowKey={key}
          index={i}
          offset={curLayout.offsets[i] ?? 0}
          bindNode={bindNode}
          renderRow={renderRow}
        />,
      );
    }

    return (
      <div ref={scrollerRef} onScroll={onScroll} data-ui="chat-timeline" className="ch-tl__scroll">
        {headerSlot}
        <div ref={canvasRef} className="ch-tl__canvas" style={{ height: curLayout.total }}>
          {visibleItems}
        </div>
      </div>
    );
  }),
);
