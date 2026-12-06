import {
  memo,
  type ReactNode,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { isPageVisible, subscribeVisibility } from '../core';
import './VirtualList.css';

export type VirtualGridProps<T> = {
  items: ReadonlyArray<T>;
  minColumnWidth: number;
  rowHeight: number | ((columnWidth: number) => number);
  gap?: number;
  overscan?: number;
  initialCount?: number;
  height?: number | string;
  useMainScroll?: boolean;
  getKey: (item: T, index: number) => string;
  renderItem: (item: T, index: number) => ReactNode;
  onNearEnd?: () => void;
  className?: string;
};

type Range = { start: number; end: number };
type GridMeasure = { cols: number; colWidth: number };

function sliceRange(
  scrollTop: number,
  viewport: number,
  rows: number,
  stride: number,
  over: number,
) {
  if (rows === 0 || stride <= 0) return { start: 0, end: 0 };
  const start = Math.max(0, Math.floor(scrollTop / stride) - over);
  const count = Math.ceil(Math.max(viewport, stride) / stride);
  const end = Math.min(rows, start + count + over * 2);
  return { start, end };
}

type WindowProps<T> = {
  items: ReadonlyArray<T>;
  startRow: number;
  endRow: number;
  cols: number;
  rowHeight: number;
  gap: number;
  getKey: (item: T, index: number) => string;
  renderItem: (item: T, index: number) => ReactNode;
};

function VirtualGridWindowImpl<T>({
  items,
  startRow,
  endRow,
  cols,
  rowHeight,
  gap,
  getKey,
  renderItem,
}: WindowProps<T>) {
  const stride = rowHeight + gap;
  const rows: ReactNode[] = [];
  for (let rowIndex = startRow; rowIndex < endRow; rowIndex += 1) {
    const start = rowIndex * cols;
    const end = Math.min(items.length, start + cols);
    const cells: ReactNode[] = [];
    for (let idx = start; idx < end; idx += 1) {
      const item = items[idx] as T;
      cells.push(
        <div key={getKey(item, idx)} className="ui-vgrid__cell">
          {renderItem(item, idx)}
        </div>,
      );
    }
    rows.push(
      <div
        key={rowIndex}
        className="ui-vgrid__row"
        style={{
          height: `${rowHeight}px`,
          gap: `${gap}px`,
          gridTemplateColumns: `repeat(${cols}, minmax(0, 1fr))`,
          transform: `translate3d(0, ${rowIndex * stride}px, 0)`,
        }}
      >
        {cells}
      </div>,
    );
  }
  return <>{rows}</>;
}

const VirtualGridWindow = memo(VirtualGridWindowImpl) as typeof VirtualGridWindowImpl;

export function VirtualGrid<T>({
  items,
  minColumnWidth,
  rowHeight,
  gap = 16,
  overscan = 3,
  initialCount,
  height,
  useMainScroll = false,
  getKey,
  renderItem,
  onNearEnd,
  className,
}: VirtualGridProps<T>) {
  const scrollerRef = useRef<HTMLDivElement | null>(null);
  const onNearEndRef = useRef(onNearEnd);
  onNearEndRef.current = onNearEnd;
  const mainRef = useRef<HTMLElement | null>(null);
  const offsetTopRef = useRef(0);
  const viewportRef = useRef(0);

  const [grid, setGrid] = useState<GridMeasure>({ cols: 4, colWidth: minColumnWidth });
  const resolvedHeight =
    typeof rowHeight === 'function' ? Math.ceil(rowHeight(grid.colWidth)) : rowHeight;
  const rows = Math.ceil(items.length / grid.cols);
  const stride = resolvedHeight + gap;
  const [range, setRange] = useState<Range>({
    start: 0,
    end: Math.min(rows, initialCount ?? 10),
  });
  const rangeRef = useRef(range);
  rangeRef.current = range;

  const measure = useCallback(() => {
    const el = scrollerRef.current;
    if (!el) return;
    const width = el.clientWidth;
    if (width > 0) {
      const nextCols = Math.max(1, Math.floor((width + gap) / (minColumnWidth + gap)));
      const nextColWidth = (width - gap * (nextCols - 1)) / nextCols;
      setGrid((prev) =>
        prev.cols === nextCols && Math.abs(prev.colWidth - nextColWidth) < 0.5
          ? prev
          : { cols: nextCols, colWidth: nextColWidth },
      );
    }
    if (useMainScroll) {
      const main = el.closest<HTMLElement>('[data-ui="main"], main');
      mainRef.current = main;
      if (main) {
        offsetTopRef.current =
          el.getBoundingClientRect().top - main.getBoundingClientRect().top + main.scrollTop;
        viewportRef.current = main.clientHeight;
        return;
      }
    }
    mainRef.current = null;
    offsetTopRef.current = 0;
    viewportRef.current = el.clientHeight;
  }, [gap, minColumnWidth, useMainScroll]);

  const update = useCallback(() => {
    const el = scrollerRef.current;
    if (!el) return;
    let scrollTop = el.scrollTop;
    let viewport = viewportRef.current || el.clientHeight;
    if (useMainScroll && mainRef.current) {
      scrollTop = Math.max(0, mainRef.current.scrollTop - offsetTopRef.current);
      viewport = viewportRef.current || mainRef.current.clientHeight;
    }
    const nextRows = Math.ceil(items.length / grid.cols);
    const next = sliceRange(scrollTop, viewport, nextRows, stride, overscan);
    if (rangeRef.current.start === next.start && rangeRef.current.end === next.end) return;
    rangeRef.current = next;
    setRange(next);
  }, [grid.cols, items.length, stride, overscan, useMainScroll]);

  useLayoutEffect(() => {
    measure();
    update();
  }, [measure, update]);

  useEffect(() => {
    const el = scrollerRef.current;
    if (!el) return;
    measure();
    const scrollTarget = useMainScroll ? (mainRef.current ?? el) : el;
    let raf = 0;
    let dirty = false;
    const flush = () => {
      raf = 0;
      dirty = false;
      update();
      if (
        onNearEndRef.current &&
        scrollTarget.scrollHeight - scrollTarget.clientHeight - scrollTarget.scrollTop <
          Math.max(420, scrollTarget.clientHeight * 0.6)
      ) {
        onNearEndRef.current();
      }
    };
    const onScroll = () => {
      if (!isPageVisible()) {
        dirty = true;
        return;
      }
      if (raf === 0) raf = requestAnimationFrame(flush);
    };
    const onResize = () => {
      if (!isPageVisible()) {
        dirty = true;
        return;
      }
      measure();
      update();
    };
    const unsubVis = subscribeVisibility((visible) => {
      if (!visible) {
        if (raf !== 0) {
          cancelAnimationFrame(raf);
          raf = 0;
          dirty = true;
        }
        return;
      }
      if (dirty) {
        measure();
        flush();
      }
    });
    const ro = new ResizeObserver(onResize);
    ro.observe(scrollTarget);
    if (scrollTarget !== el) {
      ro.observe(el);
      if (scrollTarget.firstElementChild) ro.observe(scrollTarget.firstElementChild);
    }
    scrollTarget.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      unsubVis();
      ro.disconnect();
      scrollTarget.removeEventListener('scroll', onScroll);
      if (raf !== 0) cancelAnimationFrame(raf);
    };
  }, [measure, update, useMainScroll]);

  const totalHeight = Math.max(0, rows * stride - gap);

  return (
    <div
      ref={scrollerRef}
      className={[useMainScroll ? 'ui-vlist-main' : 'ui-vlist', className]
        .filter(Boolean)
        .join(' ')}
      style={height !== undefined ? { height } : undefined}
    >
      <div className="ui-vlist__inner" style={{ height: `${totalHeight}px` }}>
        <VirtualGridWindow
          items={items}
          startRow={range.start}
          endRow={range.end}
          cols={grid.cols}
          rowHeight={resolvedHeight}
          gap={gap}
          getKey={getKey}
          renderItem={renderItem}
        />
      </div>
    </div>
  );
}
