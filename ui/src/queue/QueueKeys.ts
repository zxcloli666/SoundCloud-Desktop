import type { KeyboardEvent, RefObject } from 'react';
import { rpc, startVisibleRaf } from '../core';
import type { QueueListItem } from '../core/gen/rpc';

function afterFrame(fn: () => void) {
  let done = false;
  const stop = startVisibleRaf(() => {
    if (done) return;
    done = true;
    stop();
    fn();
  });
}

function isFocusable(item: QueueListItem | undefined): boolean {
  return item?.kind === 'track' || item?.kind === 'played';
}

export function handleQueueKeyDown({
  event,
  items,
  listRef,
  scrollRef,
  onSyncRange,
}: {
  event: KeyboardEvent<HTMLDivElement>;
  items: ReadonlyArray<QueueListItem>;
  listRef: RefObject<HTMLDivElement | null>;
  scrollRef: RefObject<HTMLDivElement | null>;
  onSyncRange: () => void;
}) {
  const slot = (event.target as HTMLElement).closest<HTMLElement>('[data-q-at]');
  if (!slot) return;
  const at = Number(slot.dataset.qAt);
  const item = items[at];
  const track = item?.kind === 'track' ? item : null;

  const focusNode = (idx: number) => {
    const el = listRef.current?.querySelector<HTMLElement>(
      `[data-q-at="${idx}"] [data-ui="queue-item"], [data-q-at="${idx}"] [data-ui="queue-played"]`,
    );
    el?.focus({ preventScroll: true });
    return Boolean(el);
  };

  const focusAt = (nextAt: number) => {
    const it = items[nextAt];
    const scroller = scrollRef.current;
    const list = listRef.current;
    if (it && scroller && list) {
      const offset =
        list.getBoundingClientRect().top -
        scroller.getBoundingClientRect().top +
        scroller.scrollTop;
      const top = offset + it.y;
      const bot = top + it.height;
      if (top < scroller.scrollTop) scroller.scrollTop = top;
      else if (bot > scroller.scrollTop + scroller.clientHeight) {
        scroller.scrollTop = bot - scroller.clientHeight;
      }
      onSyncRange();
    }
    afterFrame(() => {
      focusNode(nextAt);
    });
  };

  const seek = (from: number, step: number) => {
    for (let i = from; i >= 0 && i < items.length; i += step) {
      if (isFocusable(items[i])) return i;
    }
    return -1;
  };

  if (event.altKey && track?.sortable && (event.key === 'ArrowUp' || event.key === 'ArrowDown')) {
    const step = event.key === 'ArrowUp' ? -1 : 1;
    const destAt = seek(at + step, step);
    const dest = destAt >= 0 ? items[destAt] : undefined;
    if (dest?.kind === 'track' && dest.sortable) {
      event.preventDefault();
      event.stopPropagation();
      void rpc('player.queue_move', { from: track.index, to: dest.index }).catch(() => {});
      if (dest.group !== track.group) {
        const origin = dest.group === 'context' ? null : dest.group;
        void rpc('player.queue_set_origin', { urn: track.urn, origin }).catch(() => {});
      }
      focusAt(destAt);
    }
    return;
  }

  switch (event.key) {
    case 'ArrowDown': {
      const next = seek(at + 1, 1);
      if (next >= 0) focusAt(next);
      break;
    }
    case 'ArrowUp': {
      const prev = seek(at - 1, -1);
      if (prev >= 0) focusAt(prev);
      break;
    }
    case 'Home': {
      const first = seek(0, 1);
      if (first >= 0) focusAt(first);
      break;
    }
    case 'End': {
      const last = seek(items.length - 1, -1);
      if (last >= 0) focusAt(last);
      break;
    }
    case 'Enter':
      if (!track) return;
      if (track.tone === 'now') void rpc('player.toggle').catch(() => {});
      else void rpc('player.play_index', { index: track.index }).catch(() => {});
      break;
    case 'Delete':
    case 'Backspace':
      if (!track || track.tone === 'now') return;
      void rpc('player.queue_remove', { index: track.index }).catch(() => {});
      afterFrame(() => {
        if (!focusNode(at)) focusNode(at - 1);
      });
      break;
    default:
      return;
  }
  event.preventDefault();
  event.stopPropagation();
}
