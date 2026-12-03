import { memo, useEffect, useRef } from 'react';
import { useSlice } from '../core';
import type { LyricLine, PlayerClock } from '../core/gen/rpc';
import * as store from '../core/store';
import { extrapolatePosition } from '../ui';
import './DeckLyrics.css';

const FALLBACK_LINE_SEC = 2.6;
const MIN_LINE_SEC = 0.4;

type ActiveLyric = {
  line?: LyricLine;
  next?: LyricLine;
  offset: number;
};

function sameLyric(a: ActiveLyric, b: ActiveLyric): boolean {
  return (
    a.line?.time === b.line?.time &&
    a.line?.text === b.line?.text &&
    a.next?.time === b.next?.time &&
    a.next?.text === b.next?.text &&
    a.offset === b.offset
  );
}

function useActiveLyric(urn: string | null): ActiveLyric {
  const activeIndex = useSlice('lyrics.active', (a) => (a?.track === urn ? (a.line ?? -1) : -1));
  return useSlice(
    (urn ? `lyrics:${urn}` : 'lyrics:') as `lyrics:${string}`,
    (entry): ActiveLyric => {
      if (!urn || !entry || activeIndex < 0) return { offset: 0 };
      const lines = entry.lines;
      const line = lines[activeIndex];
      if (!line || line.pause || !line.text.trim()) return { offset: entry.offset };
      let next: LyricLine | undefined;
      for (let i = activeIndex + 1; i < lines.length; i += 1) {
        const candidate = lines[i];
        if (candidate && !candidate.pause && candidate.text.trim()) {
          next = candidate;
          break;
        }
      }
      return { line, next, offset: entry.offset };
    },
    sameLyric,
  );
}

const LitLine = memo(function LitLine({
  line,
  next,
  offset,
  className,
}: {
  line: LyricLine;
  next?: LyricLine;
  offset: number;
  className: string;
}) {
  const ref = useRef<HTMLParagraphElement | null>(null);
  const chars = Array.from(line.text);

  useEffect(() => {
    const el = ref.current;
    if (!el || chars.length === 0) return;
    const reduced =
      window.matchMedia('(prefers-reduced-motion: reduce)').matches ||
      document.documentElement.dataset.perf === 'light';
    const spans = el.children;
    if (reduced) {
      for (let i = 0; i < spans.length; i += 1) spans[i]?.classList.add('is-lit');
      return;
    }
    const end = next?.time ?? line.time + FALLBACK_LINE_SEC;
    const span = Math.max(MIN_LINE_SEC, end - line.time);
    let lastLit = -1;
    let raf = 0;
    const paint = () => {
      if (document.visibilityState !== 'hidden') {
        const clock = store.get('player.clock') as PlayerClock | undefined;
        const pos = extrapolatePosition(clock, 0) + offset;
        const progress = Math.max(0, Math.min(1, (pos - line.time) / span));
        const lit = Math.ceil(chars.length * progress);
        if (lit !== lastLit) {
          for (let i = 0; i < spans.length; i += 1) {
            spans[i]?.classList.toggle('is-lit', i < lit);
          }
          lastLit = lit;
        }
      }
      raf = requestAnimationFrame(paint);
    };
    raf = requestAnimationFrame(paint);
    return () => cancelAnimationFrame(raf);
  }, [line.time, next?.time, offset, chars.length]);

  return (
    <p ref={ref} className={`deck-lyric-in ${className}`}>
      {chars.map((char, index) => (
        <span key={index} className="dk-char">
          {char}
        </span>
      ))}
    </p>
  );
});

export const LyricCurrent = memo(function LyricCurrent() {
  const urn = useSlice('ui.player_track', (v) => v?.urn ?? null);
  const { line, next, offset } = useActiveLyric(urn);
  if (!urn) return null;
  return (
    <div data-ui="deck-lyric-current" aria-live="polite" className="dk-lyric-cur">
      {line && (
        <LitLine key={line.time} line={line} next={next} offset={offset} className="dk-lyric-big" />
      )}
    </div>
  );
});

export const LyricNext = memo(function LyricNext() {
  const urn = useSlice('ui.player_track', (v) => v?.urn ?? null);
  const { next } = useActiveLyric(urn);
  if (!urn) return null;
  return (
    <div data-ui="deck-lyric-next" className="dk-lyric-next">
      {next && (
        <p key={next.time} className="deck-lyric-in dk-lyric-sub">
          {next.text}
        </p>
      )}
    </div>
  );
});

export const LyricInline = memo(function LyricInline() {
  const urn = useSlice('ui.player_track', (v) => v?.urn ?? null);
  const { line, next, offset } = useActiveLyric(urn);
  if (!urn) return null;
  return (
    <div data-ui="deck-lyrics" aria-live="polite" className="dk-lyric-inline">
      {line && (
        <LitLine
          key={line.time}
          line={line}
          next={next}
          offset={offset}
          className="dk-lyric-inline__cur"
        />
      )}
      {next && <p className="dk-lyric-inline__next">{next.text}</p>}
    </div>
  );
});
