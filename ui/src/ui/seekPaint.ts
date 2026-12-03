import type { PlayerClock } from '../core/gen/rpc';
import { extrapolatePosition, formatTime } from './clock';

export type SeekPaintTargets = {
  barsEl: HTMLDivElement | null;
  playheadEl: HTMLDivElement | null;
  fillEl: HTMLDivElement | null;
  curEl: HTMLSpanElement | null;
  durEl: HTMLButtonElement | null;
};

export type SeekPaintState = {
  clock: PlayerClock | undefined;
  durationSec: number;
  overridePos: number | null;
  hoverRatio: number | null;
  showRemaining: boolean;
  nowMs: number;
};

export function paintSeek(targets: SeekPaintTargets, state: SeekPaintState) {
  const dur = state.durationSec;
  const activePos = state.overridePos ?? extrapolatePosition(state.clock, dur, state.nowMs);
  const ratio = dur > 0 ? Math.max(0, Math.min(1, activePos / dur)) : 0;
  const pct = `${(ratio * 100).toFixed(3)}%`;

  if (targets.playheadEl) targets.playheadEl.style.left = pct;
  if (targets.fillEl) targets.fillEl.style.width = pct;

  if (targets.barsEl) {
    const nodes = targets.barsEl.children;
    const count = nodes.length;
    const preview = state.hoverRatio;
    const low = preview !== null ? Math.min(ratio, preview) : -1;
    const high = preview !== null ? Math.max(ratio, preview) : -1;
    for (let i = 0; i < count; i += 1) {
      const node = nodes[i] as HTMLElement | undefined;
      if (!node?.classList.contains('ui-seek__bar')) continue;
      const barRatio = (i + 0.5) / count;
      const played = barRatio <= ratio;
      const inPreview = preview !== null && barRatio >= low && barRatio <= high;
      node.classList.toggle('is-played', played);
      node.classList.toggle('is-preview', inPreview && !played);
    }
  }

  if (targets.curEl) {
    targets.curEl.textContent = formatTime(activePos);
  }
  if (targets.durEl && dur > 0) {
    targets.durEl.textContent = state.showRemaining
      ? `-${formatTime(Math.max(0, dur - activePos))}`
      : formatTime(dur);
  }
}

export function ratioFromClientX(el: HTMLElement, clientX: number): number {
  const rect = el.getBoundingClientRect();
  if (rect.width <= 0) return 0;
  return Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
}

export function clampPos(pos: number, durationSec: number): number {
  if (!Number.isFinite(pos) || pos <= 0) return 0;
  return durationSec > 0 ? Math.min(pos, durationSec) : pos;
}
