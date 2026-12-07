import { memo, type ReactNode, type RefObject, useEffect, useLayoutEffect, useRef } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { ChevronLeftIcon, ChevronRightIcon } from '../ui';
import './chat-chips.css';

const EDGE = 2;
const PEEK = 52;
const PAGE_SHARE = 0.7;

function markEdges(row: HTMLElement): void {
  const end = row.scrollWidth - row.clientWidth;
  row.toggleAttribute('data-before', row.scrollLeft > EDGE);
  row.toggleAttribute('data-after', row.scrollLeft < end - EDGE);
}

function revealChip(row: HTMLElement | null, smooth: boolean): void {
  const chip = row?.querySelector<HTMLElement>('[aria-pressed="true"], [aria-selected="true"]');
  if (!row || !chip) return;
  const start = chip.offsetLeft - PEEK;
  const end = chip.offsetLeft + chip.offsetWidth + PEEK - row.clientWidth;
  const left = row.scrollLeft > start ? start : row.scrollLeft < end ? end : null;
  if (left === null) return;
  row.scrollTo({ left: Math.max(0, left), behavior: smooth ? 'smooth' : 'instant' });
}

function useChipScroller(ref: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const row = ref.current;
    if (!row) return;
    const onWheel = (event: WheelEvent) => {
      if (Math.abs(event.deltaY) <= Math.abs(event.deltaX)) return;
      if (row.scrollWidth <= row.clientWidth) return;
      event.preventDefault();
      row.scrollLeft += event.deltaY;
    };
    const onScroll = () => markEdges(row);
    const observer = new ResizeObserver(onScroll);
    observer.observe(row);
    markEdges(row);
    row.addEventListener('wheel', onWheel, { passive: false });
    row.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      observer.disconnect();
      row.removeEventListener('wheel', onWheel);
      row.removeEventListener('scroll', onScroll);
    };
  }, [ref]);
}

const EdgeButton = memo(function EdgeButton({
  side,
  label,
  onClick,
}: {
  side: 'prev' | 'next';
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className={`ch-chips-${side}`}
    >
      {side === 'prev' ? <ChevronLeftIcon size={15} /> : <ChevronRightIcon size={15} />}
    </button>
  );
});

export const ChipScroller = memo(function ChipScroller({
  active,
  children,
}: {
  active: string;
  children: ReactNode;
}) {
  const t = useT();
  const perf = useSlice('themes.look', (l) => l?.perfMode ?? 'beauty');
  const smooth = perf !== 'light';
  const rowRef = useRef<HTMLDivElement>(null);
  useChipScroller(rowRef);

  useLayoutEffect(() => {
    if (rowRef.current) markEdges(rowRef.current);
  });

  useEffect(() => {
    if (active) revealChip(rowRef.current, smooth);
  }, [active, smooth]);

  const page = (direction: number) => {
    const row = rowRef.current;
    if (!row) return;
    const left = direction * row.clientWidth * PAGE_SHARE;
    row.scrollBy({ left, behavior: smooth ? 'smooth' : 'instant' });
  };

  return (
    <div className="ch-chips-wrap">
      <div ref={rowRef} className="ch-chips">
        {children}
      </div>
      <EdgeButton side="prev" label={t('chFilterBack')} onClick={() => page(-1)} />
      <EdgeButton side="next" label={t('chFilterMore')} onClick={() => page(1)} />
    </div>
  );
});
