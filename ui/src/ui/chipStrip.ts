import { type RefObject, useEffect } from 'react';

const EDGE = 2;
const PEEK = 52;

export function markChipEdges(row: HTMLElement): void {
  const end = row.scrollWidth - row.clientWidth;
  row.toggleAttribute('data-before', row.scrollLeft > EDGE);
  row.toggleAttribute('data-after', row.scrollLeft < end - EDGE);
}

export function revealChip(row: HTMLElement | null, smooth: boolean): void {
  const chip = row?.querySelector<HTMLElement>('[aria-pressed="true"], [aria-selected="true"]');
  if (!row || !chip) return;
  const start = chip.offsetLeft - PEEK;
  const end = chip.offsetLeft + chip.offsetWidth + PEEK - row.clientWidth;
  const left = row.scrollLeft > start ? start : row.scrollLeft < end ? end : null;
  if (left === null) return;
  row.scrollTo({ left: Math.max(0, left), behavior: smooth ? 'smooth' : 'instant' });
}

export function useChipScroller(
  ref: RefObject<HTMLElement | null>,
  active = true,
  wheelRef?: RefObject<HTMLElement | null>,
): void {
  useEffect(() => {
    if (!active) return;
    const row = ref.current;
    if (!row) return;
    const wheelTarget = wheelRef?.current ?? row;
    const onWheel = (event: WheelEvent) => {
      if (Math.abs(event.deltaY) <= Math.abs(event.deltaX)) return;
      if (row.scrollWidth <= row.clientWidth) return;
      event.preventDefault();
      row.scrollLeft += event.deltaY;
      markChipEdges(row);
    };
    const onScroll = () => markChipEdges(row);
    const resizeObserver = new ResizeObserver(onScroll);
    resizeObserver.observe(row);
    const mutationObserver = new MutationObserver(onScroll);
    mutationObserver.observe(row, { childList: true, subtree: true });
    markChipEdges(row);
    wheelTarget.addEventListener('wheel', onWheel, { passive: false });
    row.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      resizeObserver.disconnect();
      mutationObserver.disconnect();
      wheelTarget.removeEventListener('wheel', onWheel);
      row.removeEventListener('scroll', onScroll);
    };
  }, [ref, wheelRef, active]);
}
