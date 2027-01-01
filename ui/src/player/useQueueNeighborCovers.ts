import { useSlice } from '../core';

export function useQueueNeighborCovers() {
  const next = useSlice('ui.queue_head', (head) => head?.next_cover_raw ?? null);
  const prev = useSlice('ui.queue_head', (head) => head?.prev_cover_raw ?? null);
  return { next, prev };
}
