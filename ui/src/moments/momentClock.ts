import { isPageVisible, startVisibleRaf, subscribeVisibility } from '../core';
import type { PlayerPreview } from '../core/gen/rpc';
import * as socket from '../core/socket';
import * as store from '../core/store';

export function computeMomentShare(
  preview: PlayerPreview | undefined,
  urn: string,
  startMs: number,
  lengthMs: number,
  nowMs: number = Date.now(),
): number {
  if (!preview || preview.urn !== urn || preview.kind !== 'moment' || lengthMs <= 0) return 0;
  const elapsed = preview.phase === 'playing' ? Math.max(0, nowMs - preview.at) : 0;
  const pos = preview.pos + elapsed;
  return Math.min(1, Math.max(0, (pos - startMs) / lengthMs));
}

export function driveMomentProgress(
  urn: string,
  startMs: number,
  lengthMs: number,
  onShare: (share: number) => void,
): () => void {
  let stopRaf: (() => void) | null = null;
  let dead = false;

  const readPreview = () => store.get('player.preview') as PlayerPreview | undefined;
  const isPlaying = (preview: PlayerPreview | undefined) =>
    preview?.urn === urn && preview.kind === 'moment' && preview.phase === 'playing';

  const clearRaf = () => {
    stopRaf?.();
    stopRaf = null;
  };

  const paint = () => {
    if (dead || !isPageVisible()) return;
    const preview = readPreview();
    onShare(computeMomentShare(preview, urn, startMs, lengthMs));
    if (!isPlaying(preview)) clearRaf();
  };

  const sync = () => {
    if (dead) return;
    paint();
    if (isPlaying(readPreview())) {
      if (!stopRaf) {
        stopRaf = startVisibleRaf(paint, { onShow: paint });
      }
    } else {
      clearRaf();
    }
  };

  const release = socket.hold('player.preview');
  const unsub = store.listen('player.preview', sync);
  const unsubVis = subscribeVisibility((visible) => {
    if (visible) paint();
  });
  sync();

  return () => {
    dead = true;
    clearRaf();
    unsubVis();
    unsub();
    release();
  };
}
