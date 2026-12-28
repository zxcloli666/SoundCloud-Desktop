import {
  type ReactNode,
  type RefObject,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { bindScrollSync } from '../core';
import type { UiScroll } from '../core/gen/rpc';
import * as store from '../core/store';
import { normalizePathname } from '../router';
import './VirtualList.css';

export { VirtualGrid, type VirtualGridProps } from './VirtualGrid';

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
  innerRef?: RefObject<HTMLDivElement | null>;
  overlay?: ReactNode;
  className?: string;
};

type Range = { start: number; end: number };

function savedOffset(useMainScroll: boolean): number {
  const pathname = normalizePathname(window.location.pathname);
  if (pathname === '/') return 0;
  const saved = store.get('ui.scroll') as UiScroll | undefined;
  if (!saved || saved.pathname !== pathname) return 0;
  const raw = useMainScroll ? saved.page_top : saved.list_top;
  return Number.isFinite(raw) && raw > 0 ? Math.round(raw) : 0;
}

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
  innerRef,
  overlay,
  className,
}: VirtualListProps<T>) {
  const scrollerRef = useRef<HTMLDivElement | null>(null);
  const onNearEndRef = useRef(onNearEnd);
  onNearEndRef.current = onNearEnd;
  const stride = rowHeight + gap;
  const total = items.length;
  const [fullOverscan, setFullOverscan] = useState(false);
  const effectiveOverscan = fullOverscan ? overscan : Math.min(overscan, 1);
  const [range, setRange] = useState<Range>(() => {
    const startOffset = savedOffset(useMainScroll);
    const estViewport = Math.max(360, window.innerHeight - 220);
    if (startOffset > 0 && stride > 0) {
      return sliceRange(startOffset, estViewport, total, stride, Math.min(overscan, 1));
    }
    const base = initialCount ?? Math.ceil(estViewport / Math.max(stride, 1)) + 2;
    return { start: 0, end: Math.min(total, base) };
  });
  const rangeRef = useRef(range);
  rangeRef.current = range;
  const mainRef = useRef<HTMLElement | null>(null);
  const offsetTopRef = useRef(0);
  const viewportRef = useRef(Math.max(360, window.innerHeight - 220));
  const mountedRef = useRef(false);

  useEffect(() => {
    let raf2 = 0;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const raf1 = requestAnimationFrame(() => {
      raf2 = requestAnimationFrame(() => {
        timer = setTimeout(() => setFullOverscan(true), 40);
      });
    });
    return () => {
      cancelAnimationFrame(raf1);
      if (raf2 !== 0) cancelAnimationFrame(raf2);
      if (timer !== null) clearTimeout(timer);
    };
  }, []);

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
    const next = sliceRange(scrollTop, viewport, total, stride, effectiveOverscan);
    if (rangeRef.current.start === next.start && rangeRef.current.end === next.end) return;
    rangeRef.current = next;
    setRange(next);
  }, [total, stride, effectiveOverscan, useMainScroll]);
  const updateRef = useRef(update);
  updateRef.current = update;

  useLayoutEffect(() => {
    const el = scrollerRef.current;
    if (!mountedRef.current) {
      mountedRef.current = true;
      if (el && !useMainScroll) {
        const desired = savedOffset(false);
        if (desired > 0) {
          el.scrollTop = desired;
        }
      }
      return;
    }
    measure();
    update();
  }, [measure, update, useMainScroll]);

  useEffect(() => {
    const el = scrollerRef.current;
    if (!el) return;
    const scrollTarget = useMainScroll
      ? (el.closest<HTMLElement>('[data-ui="main"], main') ?? el)
      : el;
    if (useMainScroll) mainRef.current = scrollTarget === el ? null : scrollTarget;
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
    const onResize = (entries: ResizeObserverEntry[]) => {
      const box = entries[0]?.contentRect;
      if (box && box.height > 0 && !useMainScroll) {
        viewportRef.current = box.height;
        if (!fullOverscan) {
          const next = sliceRange(el.scrollTop, box.height, total, stride, effectiveOverscan);
          if (next.start >= rangeRef.current.start && next.end <= rangeRef.current.end) {
            return;
          }
        }
      } else {
        measure();
      }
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
  }, [effectiveOverscan, fullOverscan, measure, stride, total, update, useMainScroll]);

  useEffect(() => {
    if (useMainScroll) return;
    const el = scrollerRef.current;
    if (!el?.closest('[data-ui="main"]')) return;
    const pathname = normalizePathname(window.location.pathname);
    if (pathname === '/') return;
    return bindScrollSync(el, 'listTop', pathname, () => updateRef.current());
  }, [useMainScroll]);

  const totalHeight = Math.max(0, total * stride - gap);

  return (
    <div
      ref={scrollerRef}
      className={[useMainScroll ? 'ui-vlist-main' : 'ui-vlist', className]
        .filter(Boolean)
        .join(' ')}
      style={height !== undefined ? { height } : undefined}
    >
      <div ref={innerRef} className="ui-vlist__inner" style={{ height: `${totalHeight}px` }}>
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
        {overlay}
      </div>
    </div>
  );
}
