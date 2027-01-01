import {
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';
import { nextVisibleFrame } from '../core/visibility';
import { bindShelfWheel } from './chipStrip';
import { ChevronLeftIcon, ChevronRightIcon } from './Icons';
import { sliceRange } from './sliceRange';
import './Shelf.css';

const DRAG_THRESHOLD = 6;
const PAGE_RATIO = 0.8;
const DEFAULT_OVERSCAN = 4;
const VIRTUAL_THRESHOLD = 28;

export type ShelfProps<T> = {
  items?: ReadonlyArray<T>;
  itemWidth?: number;
  gap?: number;
  overscan?: number;
  virtualThreshold?: number;
  getKey?: (item: T, index: number) => string;
  renderItem?: (item: T, index: number) => ReactNode;
  children?: ReactNode;
  activeKey?: string;
  prevLabel: string;
  nextLabel: string;
  onNearEnd?: () => void;
  className?: string;
};

type WindowRange = { start: number; end: number };

export function Shelf<T>({
  items,
  itemWidth,
  gap = 16,
  overscan = DEFAULT_OVERSCAN,
  virtualThreshold = VIRTUAL_THRESHOLD,
  getKey,
  renderItem,
  children,
  activeKey,
  prevLabel,
  nextLabel,
  onNearEnd,
  className,
}: ShelfProps<T>) {
  const rootRef = useRef<HTMLDivElement | null>(null);
  const trackRef = useRef<HTMLDivElement | null>(null);
  const dragRef = useRef({
    active: false,
    dragging: false,
    pointerId: -1,
    startX: 0,
    startLeft: 0,
  });
  const onNearEndRef = useRef(onNearEnd);
  onNearEndRef.current = onNearEnd;

  const total = items?.length ?? 0;
  const virtualized = Boolean(
    items && itemWidth && getKey && renderItem && total > virtualThreshold,
  );
  const stride = (itemWidth ?? 0) + gap;

  const [range, setRange] = useState<WindowRange>(() =>
    virtualized ? { start: 0, end: Math.min(total, 16) } : { start: 0, end: total },
  );
  const rangeRef = useRef(range);
  rangeRef.current = range;

  const syncShelf = useCallback(
    (scroll: boolean) => {
      const root = rootRef.current;
      const el = trackRef.current;
      if (!root || !el) return;
      const left = el.scrollLeft;
      const width = el.clientWidth;
      const remaining = el.scrollWidth - width - left;
      root.toggleAttribute('data-prev', left > 4);
      root.toggleAttribute('data-next', remaining > 4);
      if (virtualized) {
        const next = sliceRange(left, width, total, stride, overscan);
        if (rangeRef.current.start !== next.start || rangeRef.current.end !== next.end) {
          rangeRef.current = next;
          setRange(next);
        }
      }
      if (scroll && remaining < Math.max(420, width * 0.45)) onNearEndRef.current?.();
    },
    [virtualized, total, stride, overscan],
  );

  useEffect(() => {
    const el = trackRef.current;
    if (!el) return;
    const unbind = bindShelfWheel(el);
    let raf: (() => void) | null = null;
    let pendingScroll = false;
    const schedule = (scroll: boolean) => {
      if (scroll) pendingScroll = true;
      if (!raf) {
        raf = nextVisibleFrame(() => {
          raf = null;
          const nearEnd = pendingScroll;
          pendingScroll = false;
          syncShelf(nearEnd);
        });
      }
    };
    schedule(false);
    const onScroll = () => schedule(true);
    const ro = new ResizeObserver(() => schedule(false));
    ro.observe(el);
    const mo = new MutationObserver(() => schedule(false));
    mo.observe(el, { childList: true });
    el.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      unbind();
      ro.disconnect();
      mo.disconnect();
      el.removeEventListener('scroll', onScroll);
      raf?.();
    };
  }, [syncShelf]);

  useEffect(() => {
    const el = trackRef.current;
    if (!activeKey || !el) return;
    const smooth = document.documentElement.dataset.perf !== 'light';
    if (virtualized && items && getKey && itemWidth) {
      const idx = items.findIndex((item, i) => getKey(item, i) === activeKey);
      if (idx < 0) return;
      const targetLeft = idx * stride - (el.clientWidth - itemWidth) / 2;
      el.scrollTo({ left: Math.max(0, targetLeft), behavior: smooth ? 'smooth' : 'auto' });
      return;
    }
    const target = el.querySelector<HTMLElement>(`[data-scroll-key="${CSS.escape(activeKey)}"]`);
    if (!target) return;
    const box = el.getBoundingClientRect();
    const rect = target.getBoundingClientRect();
    const left = el.scrollLeft + rect.left - box.left - (el.clientWidth - rect.width) / 2;
    el.scrollTo({ left: Math.max(0, left), behavior: smooth ? 'smooth' : 'auto' });
  }, [activeKey, virtualized, items, getKey, itemWidth, stride]);

  const page = (dir: -1 | 1) => {
    const el = trackRef.current;
    if (!el) return;
    const smooth = document.documentElement.dataset.perf !== 'light';
    el.scrollBy({
      left: dir * el.clientWidth * PAGE_RATIO,
      behavior: smooth ? 'smooth' : 'auto',
    });
  };

  const onPointerDown = (e: ReactPointerEvent<HTMLDivElement>) => {
    if (!e.isPrimary || e.button !== 0) return;
    const el = trackRef.current;
    if (!el) return;
    dragRef.current = {
      active: true,
      dragging: false,
      pointerId: e.pointerId,
      startX: e.clientX,
      startLeft: el.scrollLeft,
    };
  };

  const onPointerMove = (e: ReactPointerEvent<HTMLDivElement>) => {
    const el = trackRef.current;
    const drag = dragRef.current;
    if (!el || !drag.active || drag.pointerId !== e.pointerId) return;
    if (!e.buttons) {
      stopDrag(e.pointerId);
      return;
    }
    const dx = e.clientX - drag.startX;
    if (!drag.dragging && Math.abs(dx) > DRAG_THRESHOLD) {
      drag.dragging = true;
      el.setPointerCapture(drag.pointerId);
    }
    if (!drag.dragging) return;
    el.scrollLeft = drag.startLeft - dx;
    e.preventDefault();
  };

  const stopDrag = (pointerId: number) => {
    const el = trackRef.current;
    const drag = dragRef.current;
    if (!drag.active || drag.pointerId !== pointerId) return;
    if (el?.hasPointerCapture(pointerId)) el.releasePointerCapture(pointerId);
    drag.active = false;
    window.setTimeout(() => {
      drag.dragging = false;
    }, 0);
  };

  const totalWidth = virtualized ? Math.max(0, total * stride - gap) : 0;

  return (
    <div
      ref={rootRef}
      data-ui="shelf"
      className={['ui-shelf', className].filter(Boolean).join(' ')}
    >
      <div
        ref={trackRef}
        className="ui-shelf__track"
        style={{ gap: virtualized ? undefined : `${gap}px` }}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={(e) => stopDrag(e.pointerId)}
        onLostPointerCapture={(e) => stopDrag(e.pointerId)}
        onPointerCancel={(e) => stopDrag(e.pointerId)}
        onClickCapture={(e) => {
          if (dragRef.current.dragging) {
            e.preventDefault();
            e.stopPropagation();
          }
        }}
      >
        {virtualized && items && getKey && renderItem ? (
          <div className="ui-shelf__spacer" style={{ width: `${totalWidth}px` }}>
            {items.slice(range.start, range.end).map((item, offset) => {
              const index = range.start + offset;
              return (
                <div
                  key={getKey(item, index)}
                  className="ui-shelf__slot"
                  style={{
                    width: `${itemWidth}px`,
                    transform: `translate3d(${index * stride}px, 0, 0)`,
                  }}
                >
                  {renderItem(item, index)}
                </div>
              );
            })}
          </div>
        ) : items && getKey && renderItem ? (
          items.map((item, index) => (
            <div key={getKey(item, index)} className="ui-shelf__item">
              {renderItem(item, index)}
            </div>
          ))
        ) : (
          children
        )}
      </div>

      <button
        type="button"
        aria-label={prevLabel}
        title={prevLabel}
        onClick={() => page(-1)}
        className="ui-shelf__arrow ui-shelf__arrow--prev"
      >
        <ChevronLeftIcon size={18} />
      </button>
      <button
        type="button"
        aria-label={nextLabel}
        title={nextLabel}
        onClick={() => page(1)}
        className="ui-shelf__arrow ui-shelf__arrow--next"
      >
        <ChevronRightIcon size={18} />
      </button>
    </div>
  );
}
