import {
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { bindShelfWheel } from './chipStrip';
import { ChevronLeftIcon, ChevronRightIcon } from './Icons';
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

function computeRange(
  scrollLeft: number,
  viewport: number,
  total: number,
  stride: number,
  overscan: number,
): WindowRange {
  if (total === 0 || stride <= 0) return { start: 0, end: 0 };
  const start = Math.max(0, Math.floor(scrollLeft / stride) - overscan);
  const visible = Math.ceil(Math.max(viewport, stride) / stride);
  const end = Math.min(total, start + visible + overscan * 2);
  return { start, end };
}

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

  const syncEdges = useCallback(() => {
    const root = rootRef.current;
    const el = trackRef.current;
    if (!root || !el) return;
    const prev = el.scrollLeft > 4;
    const next = el.scrollWidth - el.clientWidth - el.scrollLeft > 4;
    root.toggleAttribute('data-prev', prev);
    root.toggleAttribute('data-next', next);
  }, []);

  const syncVirtual = useCallback(() => {
    if (!virtualized) return;
    const el = trackRef.current;
    if (!el) return;
    const next = computeRange(el.scrollLeft, el.clientWidth, total, stride, overscan);
    if (rangeRef.current.start === next.start && rangeRef.current.end === next.end) return;
    rangeRef.current = next;
    setRange(next);
  }, [virtualized, total, stride, overscan]);

  useLayoutEffect(() => {
    syncEdges();
    syncVirtual();
  }, [syncEdges, syncVirtual]);

  useEffect(() => {
    const el = trackRef.current;
    if (!el) return;
    const unbind = bindShelfWheel(el);
    let raf = 0;
    const onScroll = () => {
      syncEdges();
      if (virtualized) {
        if (raf === 0) {
          raf = requestAnimationFrame(() => {
            raf = 0;
            syncVirtual();
          });
        }
      }
      if (
        onNearEndRef.current &&
        el.scrollWidth - el.clientWidth - el.scrollLeft < Math.max(420, el.clientWidth * 0.45)
      ) {
        onNearEndRef.current();
      }
    };
    const ro = new ResizeObserver(() => {
      syncEdges();
      syncVirtual();
    });
    ro.observe(el);
    el.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      unbind();
      ro.disconnect();
      el.removeEventListener('scroll', onScroll);
      if (raf !== 0) cancelAnimationFrame(raf);
    };
  }, [syncEdges, syncVirtual, virtualized]);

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

  useEffect(() => {
    return () => {
      document.body.style.removeProperty('user-select');
    };
  }, []);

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
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    const el = trackRef.current;
    if (!el) return;
    dragRef.current = {
      active: true,
      dragging: false,
      pointerId: e.pointerId,
      startX: e.clientX,
      startLeft: el.scrollLeft,
    };
    document.body.style.userSelect = 'none';
  };

  const onPointerMove = (e: ReactPointerEvent<HTMLDivElement>) => {
    const el = trackRef.current;
    const drag = dragRef.current;
    if (!el || !drag.active || drag.pointerId !== e.pointerId) return;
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
    document.body.style.removeProperty('user-select');
  };

  const totalWidth = virtualized ? Math.max(0, total * stride - gap) : 0;

  return (
    <div
      ref={rootRef}
      data-ui="shelf"
      className={['ui-shelf', className].filter(Boolean).join(' ')}
      onPointerEnter={syncEdges}
    >
      <div
        ref={trackRef}
        className="ui-shelf__track"
        style={{ gap: virtualized ? undefined : `${gap}px` }}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={(e) => stopDrag(e.pointerId)}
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
