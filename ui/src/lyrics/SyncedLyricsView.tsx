import { memo, useCallback, useEffect, useRef } from 'react';
import { isPageVisible, startVisibleRaf, useSlice, watchSlice } from '../core';
import type { LyricLine, LyricsActive, PlayerClock } from '../core/gen/rpc';
import * as store from '../core/store';
import { extrapolatePosition, subscribeVideoOpaque, usePerfGates, videoOpaqueIn } from '../ui';
import { clamp01, lineProgress } from './marks';
import { SyncedLineRow } from './SyncedLyricsLine';
import './LyricsFade.css';
import './SyncedLyricsView.css';

export { PlainLyricsView } from './SyncedLyricsLine';

const SOFT_LEAD = 0.6;
const SOFT_TAIL = 1.4;
const FRAME_BUDGET_MS = 33;

function isOffScreen(): boolean {
  return !isPageVisible() || videoOpaqueIn() === 'player-view';
}

export const SyncedLyricsView = memo(function SyncedLyricsView({
  urn,
  lines,
  onSeek,
  variant = 'panel',
}: {
  urn: string;
  lines: ReadonlyArray<LyricLine>;
  onSeek: (seconds: number) => void;
  variant?: 'panel' | 'compact';
}) {
  const gates = usePerfGates();
  const highlight = useSlice('settings.core', (s) => s?.lyrics_highlight ?? 'word');
  const perChar = !gates.light && !gates.reduced && highlight === 'word';

  const containerRef = useRef<HTMLDivElement | null>(null);
  const linesRef = useRef(lines);
  linesRef.current = lines;
  const activeRef = useRef(-1);
  const wordRef = useRef<number | null>(null);
  const progressRef = useRef(0);
  const manualScrollRef = useRef(false);
  const lastScrollTsRef = useRef(0);
  const lineElsRef = useRef<HTMLElement[]>([]);
  const charElsRef = useRef<HTMLElement[][]>([]);
  const pauseBarsRef = useRef<Array<HTMLElement | null>>([]);

  const onPick = useCallback(
    (time: number) => {
      manualScrollRef.current = false;
      onSeek(time);
    },
    [onSeek],
  );

  useEffect(() => {
    void lines;
    const container = containerRef.current;
    if (!container) return;

    lineElsRef.current = Array.from(container.querySelectorAll<HTMLElement>('.lyric-line'));
    charElsRef.current = lineElsRef.current.map((el) =>
      Array.from(el.querySelectorAll<HTMLElement>('[data-char-index]')),
    );
    pauseBarsRef.current = lineElsRef.current.map((el) =>
      el.querySelector<HTMLElement>('.lyric-pause-bar'),
    );
    for (const bar of pauseBarsRef.current) bar?.style.removeProperty('transform');
    activeRef.current = -1;
    wordRef.current = null;
    progressRef.current = 0;
    manualScrollRef.current = false;

    const markManual = () => {
      manualScrollRef.current = true;
    };
    container.addEventListener('wheel', markManual, { passive: true });
    container.addEventListener('touchstart', markManual, { passive: true });
    container.addEventListener('pointerdown', markManual);

    const writeProgress = (i: number, p: number) => {
      const el = lineElsRef.current[i];
      if (!el) return;
      const value = clamp01(p);
      if (perChar) {
        el.style.setProperty('--lyric-progress', `${(value * 100).toFixed(2)}%`);
        el.style.setProperty('--lyric-progress-value', value.toFixed(4));
        const chars = charElsRef.current[i];
        if (chars && chars.length > 0) {
          const total = chars.length;
          const head = value * total;
          for (let c = 0; c < total; c += 1) {
            const local = clamp01((head - c + SOFT_LEAD) / SOFT_TAIL);
            const eased = local * local * (3 - 2 * local);
            chars[c]?.style.setProperty('--char-progress', eased.toFixed(4));
          }
        }
      }
      const line = linesRef.current[i];
      const bar = pauseBarsRef.current[i];
      if (bar && line?.pause) {
        bar.style.transform = `scaleX(${value.toFixed(4)})`;
      }
    };

    const setLineState = (i: number, state: string) => {
      const el = lineElsRef.current[i];
      if (!el || el.dataset.state === state) return;
      el.dataset.state = state;
      const line = linesRef.current[i];
      const bar = pauseBarsRef.current[i];
      if (state === 'past' || state === 'past-near') {
        writeProgress(i, 1);
        if (bar && line?.pause) bar.dataset.state = 'past';
      } else if (state === 'next' || state === 'next-near') {
        writeProgress(i, 0);
        if (bar && line?.pause) bar.dataset.state = '';
      } else if (state === 'active') {
        if (bar && line?.pause) bar.dataset.state = 'active';
      }
    };

    const sampleProgress = (snap: boolean) => {
      const idx = activeRef.current;
      if (idx < 0 || idx >= linesRef.current.length) return;
      const cur = linesRef.current[idx];
      if (!cur || (!perChar && !cur.pause)) return;
      const clock = store.get('player.clock') as PlayerClock | undefined;
      const pos = extrapolatePosition(clock, 0);
      const target = lineProgress(cur.marks, pos);
      const prev = progressRef.current;
      const diff = target - prev;
      let next: number;
      if (snap) {
        next = target;
      } else if (cur.words) {
        next =
          diff < 0 && diff > -0.05
            ? prev
            : diff < 0
              ? target
              : prev + diff * (diff > 0.18 ? 0.7 : 0.45);
      } else {
        next = diff < 0 ? target : prev + diff * (diff > 0.18 || target > 0.92 ? 0.7 : 0.32);
      }
      progressRef.current = next;
      writeProgress(idx, next);
    };

    const applyActive = (active: LyricsActive | undefined) => {
      const lineEls = lineElsRef.current;
      if (lineEls.length === 0) return;
      const idx = active?.track === urn && active.line != null ? active.line : -1;
      const nextWord = active?.track === urn ? (active.word ?? null) : null;
      const lineChanged = idx !== activeRef.current;
      const wordChanged = nextWord !== wordRef.current;
      wordRef.current = nextWord;

      if (lineChanged) {
        const prev = activeRef.current;
        activeRef.current = idx;
        progressRef.current = 0;
        for (let i = 0; i < lineEls.length; i += 1) {
          let state: string;
          if (i === idx) state = 'active';
          else if (i === idx - 1) state = 'past-near';
          else if (i === idx + 1) state = 'next-near';
          else if (idx >= 0 && i < idx) state = 'past';
          else state = 'next';
          setLineState(i, state);
        }
        if (idx >= 0 && idx < lineEls.length && !manualScrollRef.current) {
          const el = lineEls[idx];
          if (el) {
            const anchor = variant === 'compact' ? 0.36 : 0.5;
            const top = el.offsetTop - container.clientHeight * anchor + el.clientHeight / 2;
            const now = performance.now();
            const behavior =
              now - lastScrollTsRef.current < 220 || prev === -1 || Math.abs(idx - prev) > 2
                ? 'auto'
                : 'smooth';
            container.scrollTo({ top: Math.max(0, top), behavior });
            lastScrollTsRef.current = now;
          }
        }
      }
      if (lineChanged || wordChanged) {
        sampleProgress(lineChanged);
      }
    };

    const stopActive = watchSlice('lyrics.active', applyActive);
    const stopNow = watchSlice('player.now', (now) => {
      container.classList.toggle('lyrics-paused', !(now?.playing ?? false));
    });

    let lastTickTs = 0;
    let stopRaf: (() => void) | null = null;
    const syncRaf = () => {
      if (isOffScreen()) {
        if (stopRaf) {
          stopRaf();
          stopRaf = null;
        }
        return;
      }
      if (stopRaf) return;
      lastTickTs = 0;
      stopRaf = startVisibleRaf(
        (ts) => {
          if (isOffScreen()) return;
          if (ts - lastTickTs < FRAME_BUDGET_MS) return;
          lastTickTs = ts;
          sampleProgress(false);
        },
        {
          onShow: () => {
            lastTickTs = 0;
            sampleProgress(true);
          },
        },
      );
    };
    syncRaf();
    const stopVideo = subscribeVideoOpaque(syncRaf);

    return () => {
      if (stopRaf) stopRaf();
      stopVideo();
      stopActive();
      stopNow();
      container.removeEventListener('wheel', markManual);
      container.removeEventListener('touchstart', markManual);
      container.removeEventListener('pointerdown', markManual);
    };
  }, [urn, lines, perChar, variant]);

  const fadeCls = variant === 'compact' ? 'ly-fade ly-fade--compact' : 'ly-fade ly-fade--panel';
  const cls = variant === 'compact' ? 'ly-sync ly-sync--compact' : 'ly-sync ly-sync--panel';

  return (
    <div className={fadeCls}>
      <div ref={containerRef} data-highlight={perChar ? 'word' : 'line'} className={cls}>
        <div className="ly-sync__list">
          {lines.map((line, i) => (
            <SyncedLineRow
              key={`${line.pause ? 'p' : 'l'}-${line.time}-${i}`}
              line={line}
              perChar={perChar}
              onPick={onPick}
            />
          ))}
        </div>
        {variant === 'panel' && <div className="ly-sync__pad" />}
      </div>
    </div>
  );
});
