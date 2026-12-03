import type { CSSProperties } from 'react';
import type { AbLoop, PlayerClock } from '../core/gen/rpc';
import { extrapolatePosition, formatSignedDelta, formatTime } from './clock';

export type SeekPaintTargets = {
  rootEl: HTMLDivElement | null;
  trackEl: HTMLDivElement | null;
  barsEl: HTMLDivElement | null;
  playheadEl: HTMLDivElement | null;
  fillEl: HTMLDivElement | null;
  curEl: HTMLSpanElement | null;
  durEl: HTMLButtonElement | null;
  needleEl: HTMLDivElement | null;
  tipEl: HTMLDivElement | null;
  tipTimeEl: HTMLSpanElement | null;
  tipDeltaEl: HTMLSpanElement | null;
};

export type SeekPaintState = {
  clock: PlayerClock | undefined;
  durationSec: number;
  overridePos: number | null;
  hoverRatio: number | null;
  showRemaining: boolean;
  disabled: boolean;
  nowMs: number;
};

export function paintSeek(targets: SeekPaintTargets, state: SeekPaintState) {
  const dur = state.durationSec;
  const activePos = state.overridePos ?? extrapolatePosition(state.clock, dur, state.nowMs);
  const ratio = dur > 0 ? Math.max(0, Math.min(1, activePos / dur)) : 0;
  const pct = `${(ratio * 100).toFixed(3)}%`;

  if (targets.playheadEl) targets.playheadEl.style.left = pct;
  if (targets.fillEl) targets.fillEl.style.width = pct;
  if (targets.trackEl) targets.trackEl.setAttribute('aria-valuenow', String(Math.round(activePos)));

  if (targets.barsEl) {
    const nodes = targets.barsEl.children;
    let barCount = 0;
    for (let i = 0; i < nodes.length; i += 1) {
      if ((nodes[i] as HTMLElement | undefined)?.classList.contains('ui-seek__bar')) {
        barCount += 1;
      }
    }
    const preview = state.hoverRatio;
    const low = preview !== null ? Math.min(ratio, preview) : -1;
    const high = preview !== null ? Math.max(ratio, preview) : -1;
    let barIdx = 0;
    for (let i = 0; i < nodes.length; i += 1) {
      const node = nodes[i] as HTMLElement | undefined;
      if (!node?.classList.contains('ui-seek__bar')) continue;
      const barRatio = barCount > 0 ? (barIdx + 0.5) / barCount : 0;
      barIdx += 1;
      const played = barRatio <= ratio;
      const inPreview = preview !== null && barRatio >= low && barRatio <= high;
      node.classList.toggle('is-played', played);
      node.classList.toggle('is-preview', inPreview && !played);
    }
  }

  const hoverActive = state.hoverRatio !== null && !state.disabled && dur > 0;
  if (targets.rootEl) targets.rootEl.classList.toggle('is-hover', hoverActive);

  if (targets.needleEl && targets.tipEl) {
    if (hoverActive && state.hoverRatio !== null) {
      const hoverTime = state.hoverRatio * dur;
      const hoverPct = Math.max(8, Math.min(92, state.hoverRatio * 100));
      targets.needleEl.hidden = false;
      targets.needleEl.style.left = `${(state.hoverRatio * 100).toFixed(3)}%`;
      targets.tipEl.hidden = false;
      targets.tipEl.style.left = `${hoverPct.toFixed(2)}%`;
      if (targets.tipTimeEl) targets.tipTimeEl.textContent = formatTime(hoverTime);
      if (targets.tipDeltaEl) {
        targets.tipDeltaEl.textContent = formatSignedDelta(hoverTime - activePos);
      }
    } else {
      targets.needleEl.hidden = true;
      targets.tipEl.hidden = true;
    }
  }

  if (targets.curEl) {
    const nextCur = formatTime(activePos);
    if (targets.curEl.textContent !== nextCur) targets.curEl.textContent = nextCur;
  }
  if (targets.durEl && dur > 0) {
    const nextDur = state.showRemaining
      ? `-${formatTime(Math.max(0, dur - activePos))}`
      : formatTime(dur);
    if (targets.durEl.textContent !== nextDur) targets.durEl.textContent = nextDur;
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

export function abLoopStyle(abLoop: AbLoop | null, durationSec: number): CSSProperties | undefined {
  if (!abLoop || durationSec <= 0) return undefined;
  return {
    left: `${Math.max(0, Math.min(100, (abLoop.a / durationSec) * 100))}%`,
    width: `${Math.max(
      2,
      Math.min(100, (((abLoop.b ?? durationSec) - abLoop.a) / durationSec) * 100),
    )}%`,
  };
}
