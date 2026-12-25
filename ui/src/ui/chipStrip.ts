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

export function bindShelfWheel(row: HTMLElement, wheelTarget = row) {
  function onWheel(event: WheelEvent) {
    if (event.ctrlKey || event.defaultPrevented || Math.abs(event.deltaY) <= Math.abs(event.deltaX))
      return;
    if (row.scrollWidth <= row.clientWidth) return;
    event.preventDefault();
    const scale = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? row.clientWidth : 1;
    row.scrollLeft += event.deltaY * scale;
  }
  wheelTarget.addEventListener('wheel', onWheel, { passive: false });
  return () => wheelTarget.removeEventListener('wheel', onWheel);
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
    const unbind = bindShelfWheel(row, wheelTarget);
    const onScroll = () => markChipEdges(row);
    const resizeObserver = new ResizeObserver(onScroll);
    resizeObserver.observe(row);
    const mutationObserver = new MutationObserver(onScroll);
    mutationObserver.observe(row, { childList: true, subtree: true });
    markChipEdges(row);
    row.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      resizeObserver.disconnect();
      mutationObserver.disconnect();
      unbind();
      row.removeEventListener('scroll', onScroll);
    };
  }, [ref, wheelRef, active]);
}
