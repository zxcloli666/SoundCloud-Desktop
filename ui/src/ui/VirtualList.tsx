import { type ReactNode, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import './VirtualList.css';

export type VirtualListProps<T> = {
  items: ReadonlyArray<T>;
  rowHeight: number;
  gap?: number;
  overscan?: number;
  initialCount?: number;
  height?: number | string;
  useMainScroll?: boolean;
  getKey: (item: T, index: number) => string;
  renderRow: (item: T, index: number) => ReactNode;
  onNearEnd?: () => void;
  className?: string;
};

export type VirtualGridProps<T> = {
  items: ReadonlyArray<T>;
  minColumnWidth: number;
  rowHeight: number;
  gap?: number;
  overscan?: number;
  initialCount?: number;
  height?: number | string;
  getKey: (item: T, index: number) => string;
  renderItem: (item: T, index: number) => ReactNode;
  onNearEnd?: () => void;
  className?: string;
};

type Range = { start: number; end: number };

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

export function VirtualList<T>({
  items,
  rowHeight,
  gap = 0,
  overscan = 5,
  initialCount,
  height,
  useMainScroll = false,
  getKey,
  renderRow,
  onNearEnd,
  className,
}: VirtualListProps<T>) {
  const scrollerRef = useRef<HTMLDivElement | null>(null);
  const onNearEndRef = useRef(onNearEnd);
  onNearEndRef.current = onNearEnd;
  const stride = rowHeight + gap;
  const total = items.length;
  const [range, setRange] = useState<Range>(() => ({
    start: 0,
    end: Math.min(total, initialCount ?? 4 + overscan * 2),
  }));
  const rangeRef = useRef(range);
  rangeRef.current = range;
  const mainRef = useRef<HTMLElement | null>(null);
  const offsetTopRef = useRef(0);
  const viewportRef = useRef(0);

  const measure = useCallback(() => {
    const el = scrollerRef.current;
    if (!el) return;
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
  }, [useMainScroll]);

  const update = useCallback(() => {
    const el = scrollerRef.current;
    if (!el) return;
    let scrollTop = el.scrollTop;
    let viewport = viewportRef.current || el.clientHeight;
    if (useMainScroll) {
      const main = mainRef.current;
      if (main) {
        scrollTop = Math.max(0, main.scrollTop - offsetTopRef.current);
        viewport = viewportRef.current || main.clientHeight;
      }
    }
    const next = sliceRange(scrollTop, viewport, total, stride, overscan);
    if (rangeRef.current.start === next.start && rangeRef.current.end === next.end) return;
    rangeRef.current = next;
    setRange(next);
  }, [total, stride, overscan, useMainScroll]);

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
    const onScroll = () => {
      if (raf === 0) {
        raf = requestAnimationFrame(() => {
          raf = 0;
          update();
          if (
            onNearEndRef.current &&
            scrollTarget.scrollHeight - scrollTarget.clientHeight - scrollTarget.scrollTop <
              Math.max(360, scrollTarget.clientHeight * 0.5)
          ) {
            onNearEndRef.current();
          }
        });
      }
    };
    const onResize = () => {
      measure();
      update();
    };
    const ro = new ResizeObserver(onResize);
    ro.observe(scrollTarget);
    if (scrollTarget !== el) {
      ro.observe(el);
      if (scrollTarget.firstElementChild) ro.observe(scrollTarget.firstElementChild);
    }
    scrollTarget.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      ro.disconnect();
      scrollTarget.removeEventListener('scroll', onScroll);
      if (raf !== 0) cancelAnimationFrame(raf);
    };
  }, [measure, update, useMainScroll]);

  const totalHeight = Math.max(0, total * stride - gap);

  return (
    <div
      ref={scrollerRef}
      className={[useMainScroll ? 'ui-vlist-main' : 'ui-vlist', className]
        .filter(Boolean)
        .join(' ')}
      style={height !== undefined ? { height } : undefined}
    >
      <div className="ui-vlist__inner" style={{ height: `${totalHeight}px` }}>
        {items.slice(range.start, range.end).map((item, offset) => {
          const index = range.start + offset;
          return (
            <div
              key={getKey(item, index)}
              className="ui-vlist__row"
              style={{
                height: `${rowHeight}px`,
                transform: `translate3d(0, ${index * stride}px, 0)`,
              }}
            >
              {renderRow(item, index)}
            </div>
          );
        })}
      </div>
    </div>
  );
}

export function VirtualGrid<T>({
  items,
  minColumnWidth,
  rowHeight,
  gap = 16,
  overscan = 3,
  height,
  getKey,
  renderItem,
  onNearEnd,
  className,
}: VirtualGridProps<T>) {
  const scrollerRef = useRef<HTMLDivElement | null>(null);
  const onNearEndRef = useRef(onNearEnd);
  onNearEndRef.current = onNearEnd;
  const [cols, setCols] = useState(4);
  const rows = Math.ceil(items.length / cols);
  const stride = rowHeight + gap;
  const [range, setRange] = useState<Range>({ start: 0, end: Math.min(rows, 10) });
  const rangeRef = useRef(range);
  rangeRef.current = range;

  const update = useCallback(() => {
    const el = scrollerRef.current;
    if (!el) return;
    const width = el.clientWidth;
    const nextCols = Math.max(1, Math.floor((width + gap) / (minColumnWidth + gap)));
    setCols((prev) => (prev === nextCols ? prev : nextCols));
    const nextRows = Math.ceil(items.length / nextCols);
    const next = sliceRange(el.scrollTop, el.clientHeight, nextRows, stride, overscan);
    if (rangeRef.current.start === next.start && rangeRef.current.end === next.end) return;
    rangeRef.current = next;
    setRange(next);
  }, [gap, minColumnWidth, items.length, stride, overscan]);

  useLayoutEffect(update, [update]);

  useEffect(() => {
    const el = scrollerRef.current;
    if (!el) return;
    let raf = 0;
    const onScroll = () => {
      if (raf === 0) {
        raf = requestAnimationFrame(() => {
          raf = 0;
          update();
          if (
            onNearEndRef.current &&
            el.scrollHeight - el.clientHeight - el.scrollTop < Math.max(360, el.clientHeight * 0.5)
          ) {
            onNearEndRef.current();
          }
        });
      }
    };
    const ro = new ResizeObserver(update);
    ro.observe(el);
    el.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      ro.disconnect();
      el.removeEventListener('scroll', onScroll);
      if (raf !== 0) cancelAnimationFrame(raf);
    };
  }, [update]);

  const totalHeight = Math.max(0, rows * stride - gap);
  const visibleRows: number[] = [];
  for (let r = range.start; r < range.end; r += 1) visibleRows.push(r);

  return (
    <div
      ref={scrollerRef}
      className={['ui-vlist', className].filter(Boolean).join(' ')}
      style={height !== undefined ? { height } : undefined}
    >
      <div className="ui-vlist__inner" style={{ height: `${totalHeight}px` }}>
        {visibleRows.map((rowIndex) => {
          const start = rowIndex * cols;
          const slice = items.slice(start, start + cols);
          return (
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
              {slice.map((item, col) => (
                <div key={getKey(item, start + col)} className="ui-vgrid__cell">
                  {renderItem(item, start + col)}
                </div>
              ))}
            </div>
          );
        })}
      </div>
    </div>
  );
}
