import type { PointerEvent as ReactPointerEvent, RefObject } from 'react';
import { rpc, startVisibleRaf } from '../core';
import type { QueueGroup, QueueListItem } from '../core/gen/rpc';
import type { QueueDragMeta } from './QueueRow';

const THRESHOLD_PX = 5;
const EDGE_PX = 48;
const MAX_SCROLL_PX = 14;

export type QueueDropTarget = {
  index: number;
  group: QueueGroup;
  indicatorY: number;
};

export function resolveDropTarget(
  items: ReadonlyArray<QueueListItem>,
  localY: number,
  fromIndex: number,
): QueueDropTarget | null {
  let firstSortable: Extract<QueueListItem, { kind: 'track' }> | null = null;
  let lastSortable: Extract<QueueListItem, { kind: 'track' }> | null = null;
  let best: Extract<QueueListItem, { kind: 'track' }> | null = null;
  let bestDist = Number.POSITIVE_INFINITY;

  for (let i = 0; i < items.length; i += 1) {
    const it = items[i];
    if (it?.kind !== 'track' || !it.sortable) continue;
    if (!firstSortable) firstSortable = it;
    lastSortable = it;
    const mid = it.y + it.height / 2;
    const dist = Math.abs(localY - mid);
    if (dist < bestDist) {
      bestDist = dist;
      best = it;
    }
  }

  if (!best || !firstSortable || !lastSortable) return null;
  if (localY < firstSortable.y) best = firstSortable;
  else if (localY > lastSortable.y + lastSortable.height) best = lastSortable;

  const indicatorY = best.index > fromIndex ? best.y + best.height : best.y;
  return {
    index: best.index,
    group: best.group,
    indicatorY,
  };
}

export function startQueueDrag({
  event,
  meta,
  itemsRef,
  listRef,
  scrollRef,
  ghostRef,
  lineRef,
  onStart,
  onEnd,
}: {
  event: ReactPointerEvent<HTMLSpanElement>;
  meta: QueueDragMeta;
  itemsRef: RefObject<ReadonlyArray<QueueListItem>>;
  listRef: RefObject<HTMLDivElement | null>;
  scrollRef: RefObject<HTMLDivElement | null>;
  ghostRef: RefObject<HTMLDivElement | null>;
  lineRef: RefObject<HTMLDivElement | null>;
  onStart: (meta: QueueDragMeta) => void;
  onEnd: () => void;
}) {
  if (event.button !== 0) return;
  event.preventDefault();
  event.stopPropagation();

  const handle = event.currentTarget;
  const rowEl = handle.closest<HTMLElement>('[data-ui="queue-item"]');
  const rowRect = rowEl?.getBoundingClientRect();
  const offsetX = rowRect ? event.clientX - rowRect.left : 14;
  const offsetY = rowRect ? event.clientY - rowRect.top : 26;
  const width = rowRect ? rowRect.width : 340;
  const startX = event.clientX;
  const startY = event.clientY;
  let clientX = startX;
  let clientY = startY;
  let started = false;
  let target: QueueDropTarget | null = null;
  let stopScroll: (() => void) | null = null;

  try {
    handle.setPointerCapture(event.pointerId);
  } catch {}

  const paintPosition = () => {
    const ghost = ghostRef.current;
    if (ghost) {
      ghost.style.width = `${width}px`;
      ghost.style.transform = `translate3d(${clientX - offsetX}px, ${clientY - offsetY}px, 0)`;
      ghost.style.opacity = '1';
    }
    const list = listRef.current;
    if (!list) return;
    const rect = list.getBoundingClientRect();
    const localY = clientY - rect.top;
    target = resolveDropTarget(itemsRef.current, localY, meta.index);
    const line = lineRef.current;
    if (line) {
      if (target && target.index !== meta.index) {
        line.style.transform = `translate3d(0, ${target.indicatorY}px, 0)`;
        line.style.opacity = '1';
      } else {
        line.style.opacity = '0';
      }
    }
  };

  const begin = () => {
    started = true;
    onStart(meta);
    let firstFrame = true;
    stopScroll = startVisibleRaf(() => {
      if (firstFrame) {
        firstFrame = false;
        paintPosition();
      }
      const scroller = scrollRef.current;
      if (!scroller) return;
      const box = scroller.getBoundingClientRect();
      let delta = 0;
      if (clientY < box.top + EDGE_PX) {
        delta = -Math.ceil(((box.top + EDGE_PX - clientY) / EDGE_PX) * MAX_SCROLL_PX);
      } else if (clientY > box.bottom - EDGE_PX) {
        delta = Math.ceil(((clientY - (box.bottom - EDGE_PX)) / EDGE_PX) * MAX_SCROLL_PX);
      }
      if (delta !== 0) {
        scroller.scrollTop += delta;
        paintPosition();
      }
    });
  };

  const onMove = (move: PointerEvent) => {
    clientX = move.clientX;
    clientY = move.clientY;
    if (!started) {
      const dx = clientX - startX;
      const dy = clientY - startY;
      if (dx * dx + dy * dy < THRESHOLD_PX * THRESHOLD_PX) return;
      begin();
      return;
    }
    paintPosition();
  };

  const finish = (commit: boolean) => {
    stopScroll?.();
    stopScroll = null;
    window.removeEventListener('pointermove', onMove);
    window.removeEventListener('pointerup', onUp);
    window.removeEventListener('pointercancel', onCancel);
    if (lineRef.current) lineRef.current.style.opacity = '0';
    if (!started) return;
    const finalTarget = target;
    onEnd();
    if (!commit || !finalTarget || finalTarget.index === meta.index) return;
    void rpc('player.queue_move', { from: meta.index, to: finalTarget.index }).catch(() => {});
    if (finalTarget.group !== meta.group) {
      const origin = finalTarget.group === 'context' ? null : finalTarget.group;
      void rpc('player.queue_set_origin', { urn: meta.urn, origin }).catch(() => {});
    }
  };

  const onUp = () => finish(true);
  const onCancel = () => finish(false);

  window.addEventListener('pointermove', onMove);
  window.addEventListener('pointerup', onUp);
  window.addEventListener('pointercancel', onCancel);
}
