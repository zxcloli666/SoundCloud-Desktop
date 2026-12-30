import type { PointerEvent as ReactPointerEvent, RefObject } from 'react';
import { rpc, startVisibleRaf } from '../core';
import type { QueueGroup, QueueListItem } from '../core/gen/rpc';
import type { usePointerReorder } from '../ui/usePointerReorder';
import type { QueueDragMeta } from './QueueRow';

const EDGE_PX = 48;
const MAX_SCROLL_PX = 14;

export type QueueDropTarget = {
  index: number;
  group: QueueGroup;
  indicatorY: number;
};

type Track = Extract<QueueListItem, { kind: 'track' }>;

export function sortableTracks(items: readonly QueueListItem[]) {
  return items.filter((item): item is Track => item.kind === 'track' && item.sortable);
}

export function resolveDropTarget(
  rows: readonly Track[],
  localY: number,
  fromIndex: number,
): QueueDropTarget | null {
  let lo = 0;
  let hi = rows.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    const row = rows[mid];
    if (row && row.y + row.height / 2 < localY) lo = mid + 1;
    else hi = mid;
  }
  const prev = rows[lo - 1];
  const next = rows[lo];
  const best =
    prev && (!next || localY - (prev.y + prev.height / 2) <= next.y + next.height / 2 - localY)
      ? prev
      : next;
  if (!best) return null;
  const indicatorY = best.index > fromIndex ? best.y + best.height : best.y;
  return {
    index: best.index,
    group: best.group,
    indicatorY,
  };
}

export function startQueueDrag({
  begin,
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
  begin: ReturnType<typeof usePointerReorder>;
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
  let pointer: PointerEvent;
  let stopScroll: (() => void) | undefined;
  let dirty = false;
  const initial = itemsRef.current;
  let snapshot: readonly QueueListItem[] | undefined;
  let rows: Track[] = [];
  const targetAt = (localY: number) => {
    if (snapshot !== itemsRef.current) {
      snapshot = itemsRef.current;
      rows = sortableTracks(snapshot);
    }
    return resolveDropTarget(rows, localY, meta.index);
  };
  const paint = () => {
    if (!dirty) return;
    const scroller = scrollRef.current;
    const list = listRef.current;
    if (!list || !scroller) return;
    const { clientX, clientY } = pointer;
    const box = scroller.getBoundingClientRect();
    const localY = clientY - list.getBoundingClientRect().top;
    const target = targetAt(localY);
    const delta =
      Math.min(0, clientY - box.top - EDGE_PX) + Math.max(0, clientY - box.bottom + EDGE_PX);
    dirty = delta !== 0;
    if (delta) scroller.scrollBy(0, Math.max(-MAX_SCROLL_PX, Math.min(MAX_SCROLL_PX, delta / 3)));
    const ghost = ghostRef.current;
    if (ghost) {
      ghost.style.width = `${width}px`;
      ghost.style.transform = `translate3d(${clientX - offsetX}px, ${clientY - offsetY}px, 0)`;
      ghost.style.opacity = '1';
    }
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

  begin(event, {
    over(e) {
      pointer = e;
      dirty = true;
      if (stopScroll) return;
      onStart(meta);
      stopScroll = startVisibleRaf(paint);
    },
    end(e) {
      stopScroll?.();
      const list = listRef.current;
      const localY = e && list ? e.clientY - list.getBoundingClientRect().top : null;
      if (lineRef.current) lineRef.current.style.opacity = '0';
      onEnd();
      if (localY === null) return;
      const items = itemsRef.current;
      const target = targetAt(localY);
      if (!target || target.index === meta.index) return;
      const source = items.find((item) => item.key === meta.key);
      if (
        source?.kind !== 'track' ||
        !source.sortable ||
        source.index !== meta.index ||
        source.urn !== meta.urn ||
        source.group !== meta.group
      )
        return;
      const before = initial.find((item) => item.kind === 'track' && item.index === target.index);
      if (
        !before ||
        !items.some(
          (item) => item.kind === 'track' && item.index === target.index && item.key === before.key,
        )
      )
        return;
      void rpc('player.queue_move', { from: meta.index, to: target.index }).catch(() => {});
      if (target.group !== meta.group) {
        const origin = target.group === 'context' ? null : target.group;
        void rpc('player.queue_set_origin', { urn: meta.urn, origin }).catch(() => {});
      }
    },
  });
}
