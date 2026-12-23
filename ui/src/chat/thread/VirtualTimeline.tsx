import {
  forwardRef,
  memo,
  type ReactNode,
  useCallback,
  useEffect,
  useImperativeHandle,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { pinBottom, useRowMeasure } from './useRowMeasure';
import { VirtualRow } from './VirtualRow';
import {
  BOTTOM_SLACK,
  computeOffsets,
  EMPTY_LAYOUT,
  estimateHeight,
  firstMessageKey,
  LOAD_EDGE_PX,
  lowerBound,
  type OffsetLayout,
  OVERSCAN,
  pickAnchorIndex,
  UNREAD_KEY,
  UNREAD_TOP_GAP,
  type VirtualTimelineHandle,
  type VisibleRange,
} from './virtualMath';

export type { VirtualTimelineHandle, VisibleRange } from './virtualMath';

interface VirtualTimelineProps {
  rows: readonly string[];
  ready?: boolean;
  renderRow: (key: string, index: number) => ReactNode;
  headerSlot?: ReactNode;
  onRangeChange?: (range: VisibleRange) => void;
  onAtBottomChange?: (atBottom: boolean) => void;
  onSettledChange?: (settled: boolean) => void;
  onNearTop?: () => void;
  onNearBottom?: () => void;
  onScrollingChange?: (scrolling: boolean) => void;
}

export const VirtualTimeline = memo(
  forwardRef<VirtualTimelineHandle, VirtualTimelineProps>(function VirtualTimeline(
    {
      rows,
      ready = true,
      renderRow,
      headerSlot,
      onRangeChange,
      onAtBottomChange,
      onSettledChange,
      onNearTop,
      onNearBottom,
      onScrollingChange,
    },
    ref,
  ) {
    const scrollerRef = useRef<HTMLDivElement | null>(null);
    const canvasRef = useRef<HTMLDivElement | null>(null);
    const heightsRef = useRef<Map<string, number>>(new Map());
    const atBottomRef = useRef(false);
    const placedRef = useRef(false);
    const settledRef = useRef(false);
    const hadUnreadRef = useRef(false);
    const userScrolledRef = useRef(false);
    const prevFirstMsgRef = useRef<string | null>(null);
    const prevLastKeyRef = useRef<string | null>(null);
    const prevCountRef = useRef(0);
    const topAnchorKeyRef = useRef<string | null>(null);
    const topAnchorDeltaRef = useRef(0);
    const scrollIdleRef = useRef<number | null>(null);
    const scrollingRef = useRef(false);
    const programmaticRef = useRef(false);
    const rafRef = useRef<number | null>(null);
    const settleRafRef = useRef<number | null>(null);
    const lastRangeRef = useRef({ first: -1, last: -1 });

    const [win, setWin] = useState({ start: 0, end: 0 });
    const rowsRef = useRef(rows);
    rowsRef.current = rows;

    const layoutRef = useRef<OffsetLayout>(EMPTY_LAYOUT);
    const layoutRowsRef = useRef<readonly string[] | null>(null);
    if (layoutRowsRef.current !== rows) {
      layoutRowsRef.current = rows;
      layoutRef.current = computeOffsets(rows, heightsRef.current);
    }

    const computeWindow = useCallback(() => {
      const el = scrollerRef.current;
      const curRows = rowsRef.current;
      const { offsets } = layoutRef.current;
      if (!el || curRows.length === 0) {
        setWin((prev) => (prev.start === 0 && prev.end === 0 ? prev : { start: 0, end: 0 }));
        return;
      }
      const base = canvasRef.current?.offsetTop ?? 0;
      const st = el.scrollTop - base;
      const vh = el.clientHeight;
      const firstVis = lowerBound(offsets, Math.max(0, st));
      const lastVis = Math.min(curRows.length - 1, lowerBound(offsets, Math.max(0, st + vh)));
      const start = Math.max(0, firstVis - OVERSCAN);
      const end = Math.min(curRows.length, lastVis + 1 + OVERSCAN);

      const anchorIdx = pickAnchorIndex(curRows, firstVis);
      topAnchorKeyRef.current = curRows[anchorIdx] ?? null;
      topAnchorDeltaRef.current = st - (offsets[anchorIdx] ?? 0);

      const distBottom = Math.max(0, el.scrollHeight - el.clientHeight - el.scrollTop);
      const nextAtBottom = distBottom <= BOTTOM_SLACK;
      if (settledRef.current) {
        if (nextAtBottom !== atBottomRef.current) {
          atBottomRef.current = nextAtBottom;
          onAtBottomChange?.(nextAtBottom);
        }
        if (el.scrollTop <= LOAD_EDGE_PX) onNearTop?.();
        if (distBottom <= LOAD_EDGE_PX) onNearBottom?.();
        if (firstVis !== lastRangeRef.current.first || lastVis !== lastRangeRef.current.last) {
          lastRangeRef.current = { first: firstVis, last: lastVis };
          onRangeChange?.({ start, end, firstVisible: firstVis, lastVisible: lastVis });
        }
      }
      setWin((prev) => (prev.start === start && prev.end === end ? prev : { start, end }));
    }, [onAtBottomChange, onNearTop, onNearBottom, onRangeChange]);

    const scheduleWindow = useCallback(() => {
      if (rafRef.current !== null) return;
      rafRef.current = window.requestAnimationFrame(() => {
        rafRef.current = null;
        computeWindow();
      });
    }, [computeWindow]);

    const onMeasured = useCallback(() => {
      scheduleWindow();
    }, [scheduleWindow]);

    const bindNode = useRowMeasure(
      {
        rowsRef,
        heightsRef,
        layoutRef,
        scrollerRef,
        canvasRef,
        atBottomRef,
        topAnchorKeyRef,
        programmaticRef,
      },
      onMeasured,
    );

    useEffect(() => {
      const el = scrollerRef.current;
      if (!el) return;
      let height = el.clientHeight;
      const ro = new ResizeObserver(() => {
        if (Math.abs(el.clientHeight - height) <= 1) return;
        height = el.clientHeight;
        if (placedRef.current && atBottomRef.current) pinBottom(el, programmaticRef);
        scheduleWindow();
      });
      ro.observe(el);
      return () => {
        ro.disconnect();
        if (rafRef.current !== null) window.cancelAnimationFrame(rafRef.current);
        if (settleRafRef.current !== null) window.cancelAnimationFrame(settleRafRef.current);
        if (scrollIdleRef.current !== null) window.clearTimeout(scrollIdleRef.current);
        rafRef.current = null;
        settleRafRef.current = null;
      };
    }, [scheduleWindow]);

    useLayoutEffect(() => {
      const el = scrollerRef.current;
      if (!el || !ready || rows.length === 0) return;

      const setTop = (next: number) => {
        programmaticRef.current = true;
        el.scrollTop = next;
      };
      const cur = layoutRef.current;
      const base = canvasRef.current?.offsetTop ?? 0;
      const firstMsg = firstMessageKey(rows);
      const lastKey = rows[rows.length - 1] ?? null;
      const unreadIdx = rows.indexOf(UNREAD_KEY);

      const placeInitial = () => {
        const liveEl = scrollerRef.current;
        if (!liveEl) return;
        const liveRows = rowsRef.current;
        const liveBase = canvasRef.current?.offsetTop ?? 0;
        const liveLayout = layoutRef.current;
        const liveUnread = liveRows.indexOf(UNREAD_KEY);
        if (liveUnread >= 0) {
          atBottomRef.current = false;
          topAnchorKeyRef.current = UNREAD_KEY;
          topAnchorDeltaRef.current = -UNREAD_TOP_GAP;
          programmaticRef.current = true;
          liveEl.scrollTop = Math.max(
            0,
            liveBase + (liveLayout.offsets[liveUnread] ?? 0) - UNREAD_TOP_GAP,
          );
          const nextAtBottom =
            liveEl.scrollTop + liveEl.clientHeight >= liveEl.scrollHeight - BOTTOM_SLACK;
          atBottomRef.current = nextAtBottom;
          onAtBottomChange?.(nextAtBottom);
        } else {
          atBottomRef.current = true;
          pinBottom(liveEl, programmaticRef);
          onAtBottomChange?.(true);
        }
      };

      if (!placedRef.current) {
        placedRef.current = true;
        hadUnreadRef.current = unreadIdx >= 0;
        placeInitial();
        computeWindow();
        if (settleRafRef.current !== null) window.cancelAnimationFrame(settleRafRef.current);
        settleRafRef.current = window.requestAnimationFrame(() => {
          settleRafRef.current = null;
          if (!userScrolledRef.current) placeInitial();
          settledRef.current = true;
          onSettledChange?.(true);
          computeWindow();
        });
        prevFirstMsgRef.current = firstMsg;
        prevLastKeyRef.current = lastKey;
        prevCountRef.current = rows.length;
        return;
      }

      if (unreadIdx >= 0 && !hadUnreadRef.current && !userScrolledRef.current) {
        hadUnreadRef.current = true;
        atBottomRef.current = false;
        topAnchorKeyRef.current = UNREAD_KEY;
        topAnchorDeltaRef.current = -UNREAD_TOP_GAP;
        setTop(Math.max(0, base + (cur.offsets[unreadIdx] ?? 0) - UNREAD_TOP_GAP));
        const nextAtBottom = el.scrollTop + el.clientHeight >= el.scrollHeight - BOTTOM_SLACK;
        atBottomRef.current = nextAtBottom;
        onAtBottomChange?.(nextAtBottom);
      } else if (prevFirstMsgRef.current && firstMsg !== prevFirstMsgRef.current) {
        const anchorKey = topAnchorKeyRef.current ?? prevFirstMsgRef.current;
        const nextIdx = rows.indexOf(anchorKey);
        if (nextIdx > 0) {
          setTop(Math.max(0, base + (cur.offsets[nextIdx] ?? 0) + topAnchorDeltaRef.current));
        }
      } else if (
        atBottomRef.current &&
        (lastKey !== prevLastKeyRef.current || rows.length > prevCountRef.current)
      ) {
        pinBottom(el, programmaticRef);
      }

      prevFirstMsgRef.current = firstMsg;
      prevLastKeyRef.current = lastKey;
      prevCountRef.current = rows.length;
      computeWindow();
    }, [rows, ready, computeWindow, onAtBottomChange, onSettledChange]);

    const onScroll = useCallback(() => {
      if (programmaticRef.current) {
        programmaticRef.current = false;
      } else {
        userScrolledRef.current = true;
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
      scheduleWindow();
    }, [scheduleWindow, onScrollingChange]);

    const onWheel = useCallback(
      (event: { deltaY: number }) => {
        userScrolledRef.current = true;
        const el = scrollerRef.current;
        if (el && event.deltaY < 0 && el.scrollTop <= LOAD_EDGE_PX) onNearTop?.();
      },
      [onNearTop],
    );

    useImperativeHandle(
      ref,
      () => ({
        scrollToBottom(smooth = false) {
          const el = scrollerRef.current;
          if (!el) return;
          userScrolledRef.current = true;
          atBottomRef.current = true;
          onAtBottomChange?.(true);
          programmaticRef.current = true;
          el.scrollTo({
            top: Math.max(0, el.scrollHeight - el.clientHeight),
            behavior: smooth ? 'smooth' : 'instant',
          });
        },
        scrollToKey(key: string) {
          const el = scrollerRef.current;
          const idx = rowsRef.current.indexOf(key);
          if (!el || idx < 0) return false;
          userScrolledRef.current = true;
          const base = canvasRef.current?.offsetTop ?? 0;
          const off = base + (layoutRef.current.offsets[idx] ?? 0);
          const h = heightsRef.current.get(key) ?? estimateHeight(key);
          programmaticRef.current = true;
          el.scrollTo({ top: Math.max(0, off - (el.clientHeight - h) / 2), behavior: 'smooth' });
          return true;
        },
        isAtBottom: () => atBottomRef.current,
      }),
      [onAtBottomChange],
    );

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
      <div
        ref={scrollerRef}
        onScroll={onScroll}
        onWheel={onWheel}
        data-ui="chat-timeline"
        className="ch-tl__scroll"
      >
        {headerSlot}
        <div ref={canvasRef} className="ch-tl__canvas" style={{ height: curLayout.total }}>
          {visibleItems}
        </div>
      </div>
    );
  }),
);
