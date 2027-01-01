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

export type SeekPaintCache = {
  lastPct: string;
  lastRatio: number;
  lastPlayheadPx: number;
  lastRoundedPos: number;
  lastPlayedIdx: number;
  lastPreviewLow: number;
  lastPreviewHigh: number;
  lastHoverActive: boolean | null;
  lastHoverPct: string;
  barsEl: HTMLDivElement | null;
  barsWidthEl: HTMLDivElement | null;
  barsWidth: number;
  barCount: number;
  barNodes: HTMLElement[];
};

export function createSeekPaintCache(): SeekPaintCache {
  return {
    lastPct: '',
    lastRatio: -1,
    lastPlayheadPx: -1,
    lastRoundedPos: -1,
    lastPlayedIdx: -1,
    lastPreviewLow: -1,
    lastPreviewHigh: -1,
    lastHoverActive: null,
    lastHoverPct: '',
    barsEl: null,
    barsWidthEl: null,
    barsWidth: 0,
    barCount: 0,
    barNodes: [],
  };
}

export type SeekPaintState = {
  clock: PlayerClock | undefined;
  durationSec: number;
  overridePos: number | null;
  hoverRatio: number | null;
  showRemaining: boolean;
  disabled: boolean;
  nowMs: number;
};

function syncBarNodes(barsEl: HTMLDivElement, cache: SeekPaintCache): HTMLElement[] {
  const children = barsEl.children;
  if (cache.barsEl === barsEl && cache.barCount === children.length) {
    return cache.barNodes;
  }
  const nodes: HTMLElement[] = [];
  for (let i = 0; i < children.length; i += 1) {
    const node = children[i] as HTMLElement | undefined;
    if (node?.classList.contains('ui-seek__bar')) nodes.push(node);
  }
  if (cache.barsEl !== barsEl) {
    cache.barsWidthEl = null;
    cache.barsWidth = 0;
  }
  cache.barsEl = barsEl;
  cache.barCount = children.length;
  cache.barNodes = nodes;
  cache.lastPlayedIdx = -1;
  cache.lastPreviewLow = -1;
  cache.lastPreviewHigh = -1;
  return nodes;
}

export function paintSeek(
  targets: SeekPaintTargets,
  state: SeekPaintState,
  cache?: SeekPaintCache,
) {
  const dur = state.durationSec;
  const activePos = state.overridePos ?? extrapolatePosition(state.clock, dur, state.nowMs);
  const ratio = dur > 0 ? Math.max(0, Math.min(1, activePos / dur)) : 0;
  const pct = `${(ratio * 100).toFixed(3)}%`;
  const roundedPos = Math.round(activePos);

  // Never read layout here: this runs every animation frame. The width is
  // measured by the ResizeObserver in useSeek and cached until it changes.
  const barsWidth = targets.barsEl
    ? cache
      ? cache.barsWidthEl === targets.barsEl
        ? cache.barsWidth
        : 0
      : targets.barsEl.clientWidth
    : 0;
  const playheadPx = barsWidth > 0 ? Math.round(ratio * Math.max(0, barsWidth - 2)) : -1;

  if (!cache || cache.lastPct !== pct || cache.lastPlayheadPx !== playheadPx) {
    if (targets.playheadEl && playheadPx >= 0) {
      targets.playheadEl.style.transform = `translate3d(${playheadPx}px, 0, 0)`;
    }
    if (targets.fillEl) targets.fillEl.style.transform = `scaleX(${ratio.toFixed(5)})`;
    if (cache) {
      cache.lastPct = pct;
      cache.lastRatio = ratio;
      cache.lastPlayheadPx = playheadPx;
    }
  }
  if (targets.trackEl && (!cache || cache.lastRoundedPos !== roundedPos)) {
    // Updating an ARIA attribute invalidates style/layout in the WebView. Only
    // do it when assistive tech can observe it or while the user is seeking,
    // instead of every second during normal playback.
    const observable =
      targets.trackEl.ownerDocument?.activeElement === targets.trackEl ||
      state.overridePos !== null ||
      !state.clock?.playing;
    if (observable) {
      targets.trackEl.setAttribute('aria-valuenow', String(roundedPos));
      if (cache) cache.lastRoundedPos = roundedPos;
    }
  }

  if (targets.barsEl) {
    const barNodes = cache
      ? syncBarNodes(targets.barsEl, cache)
      : (() => {
          const nodes: HTMLElement[] = [];
          const children = targets.barsEl.children;
          for (let i = 0; i < children.length; i += 1) {
            const node = children[i] as HTMLElement | undefined;
            if (node?.classList.contains('ui-seek__bar')) nodes.push(node);
          }
          return nodes;
        })();
    const barCount = barNodes.length;
    const preview = state.hoverRatio;
    const low = preview !== null ? Math.min(ratio, preview) : -1;
    const high = preview !== null ? Math.max(ratio, preview) : -1;
    const playedIdx = barCount > 0 ? Math.floor(ratio * barCount + 0.5) - 1 : -1;
    const previewLowIdx =
      preview !== null && barCount > 0 ? Math.max(0, Math.ceil(low * barCount - 0.5)) : -1;
    const previewHighIdx =
      preview !== null && barCount > 0
        ? Math.min(barCount - 1, Math.floor(high * barCount - 0.5))
        : -1;

    if (!cache) {
      for (let i = 0; i < barCount; i += 1) {
        const played = i <= playedIdx;
        const inPreview = preview !== null && i >= previewLowIdx && i <= previewHighIdx;
        barNodes[i]!.classList.toggle('is-played', played);
        barNodes[i]!.classList.toggle('is-preview', inPreview && !played);
      }
    } else if (
      cache.lastPlayedIdx !== playedIdx ||
      cache.lastPreviewLow !== previewLowIdx ||
      cache.lastPreviewHigh !== previewHighIdx
    ) {
      const prevPlayed = cache.lastPlayedIdx;
      const prevLow = cache.lastPreviewLow;
      const prevHigh = cache.lastPreviewHigh;
      const fullReset = prevPlayed < 0 && prevLow < 0;
      if (fullReset) {
        for (let i = 0; i < barCount; i += 1) {
          const played = i <= playedIdx;
          const inPreview = preview !== null && i >= previewLowIdx && i <= previewHighIdx;
          barNodes[i]!.classList.toggle('is-played', played);
          barNodes[i]!.classList.toggle('is-preview', inPreview && !played);
        }
      } else {
        if (playedIdx !== prevPlayed) {
          const from = Math.max(0, Math.min(playedIdx, prevPlayed) + 1);
          const to = Math.min(barCount - 1, Math.max(playedIdx, prevPlayed));
          for (let i = from; i <= to; i += 1) {
            barNodes[i]!.classList.toggle('is-played', i <= playedIdx);
          }
        }
        const ranges = [
          [prevLow, prevHigh],
          [previewLowIdx, previewHighIdx],
          [
            playedIdx !== prevPlayed ? Math.min(playedIdx, prevPlayed) + 1 : -1,
            playedIdx !== prevPlayed ? Math.max(playedIdx, prevPlayed) : -1,
          ],
        ] as const;
        for (const [rStart, rEnd] of ranges) {
          if (rStart < 0 || rEnd < rStart) continue;
          const from = Math.max(0, rStart);
          const to = Math.min(barCount - 1, rEnd);
          for (let i = from; i <= to; i += 1) {
            const played = i <= playedIdx;
            const inPreview = preview !== null && i >= previewLowIdx && i <= previewHighIdx;
            barNodes[i]!.classList.toggle('is-preview', inPreview && !played);
          }
        }
      }
      cache.lastPlayedIdx = playedIdx;
      cache.lastPreviewLow = previewLowIdx;
      cache.lastPreviewHigh = previewHighIdx;
    }
  }

  const hoverActive = state.hoverRatio !== null && !state.disabled && dur > 0;
  if (targets.rootEl && (!cache || cache.lastHoverActive !== hoverActive)) {
    targets.rootEl.classList.toggle('is-hover', hoverActive);
    if (cache) cache.lastHoverActive = hoverActive;
  }

  if (targets.needleEl && targets.tipEl) {
    if (hoverActive && state.hoverRatio !== null) {
      const hoverTime = state.hoverRatio * dur;
      const hoverRawPct = `${(state.hoverRatio * 100).toFixed(3)}%`;
      const hoverPct = Math.max(8, Math.min(92, state.hoverRatio * 100));
      if (targets.needleEl.hidden !== false) targets.needleEl.hidden = false;
      if (targets.tipEl.hidden !== false) targets.tipEl.hidden = false;
      if (!cache || cache.lastHoverPct !== hoverRawPct) {
        targets.needleEl.style.left = hoverRawPct;
        targets.tipEl.style.left = `${hoverPct.toFixed(2)}%`;
        if (cache) cache.lastHoverPct = hoverRawPct;
      }
      if (targets.tipTimeEl) {
        const nextTip = formatTime(hoverTime);
        if (targets.tipTimeEl.textContent !== nextTip) targets.tipTimeEl.textContent = nextTip;
      }
      if (targets.tipDeltaEl) {
        const nextDelta = formatSignedDelta(hoverTime - activePos);
        if (targets.tipDeltaEl.textContent !== nextDelta) {
          targets.tipDeltaEl.textContent = nextDelta;
        }
      }
    } else {
      if (targets.needleEl.hidden !== true) targets.needleEl.hidden = true;
      if (targets.tipEl.hidden !== true) targets.tipEl.hidden = true;
      if (cache) cache.lastHoverPct = '';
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

export function createSeekRefs() {
  return {
    root: null as HTMLDivElement | null,
    track: null as HTMLDivElement | null,
    bars: null as HTMLDivElement | null,
    playhead: null as HTMLDivElement | null,
    fill: null as HTMLDivElement | null,
    cur: null as HTMLSpanElement | null,
    dur: null as HTMLButtonElement | null,
    needle: null as HTMLDivElement | null,
    tip: null as HTMLDivElement | null,
    tipTime: null as HTMLSpanElement | null,
    tipDelta: null as HTMLSpanElement | null,
  };
}

export function seekTargets(r: ReturnType<typeof createSeekRefs>): SeekPaintTargets {
  return {
    rootEl: r.root,
    trackEl: r.track,
    barsEl: r.bars,
    playheadEl: r.playhead,
    fillEl: r.fill,
    curEl: r.cur,
    durEl: r.dur,
    needleEl: r.needle,
    tipEl: r.tip,
    tipTimeEl: r.tipTime,
    tipDeltaEl: r.tipDelta,
  };
}
