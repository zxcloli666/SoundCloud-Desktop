import { memo, useEffect, useRef } from 'react';
import { startVisibleRaf, useSlice } from '../core';
import type { LyricLine, PlayerClock } from '../core/gen/rpc';
import * as store from '../core/store';
import { lineProgress, PAUSE_MARKER } from '../lyrics';
import { useMobilePlayerOpen } from '../player/mobilePlayerOpen';
import { extrapolatePosition, usePerfGates } from '../ui';
import './DeckLyrics.css';

type ActiveLyric = {
  line?: LyricLine;
  next?: LyricLine;
  offset: number;
};

function sameLyric(a: ActiveLyric, b: ActiveLyric): boolean {
  return (
    a.line?.time === b.line?.time &&
    a.line?.text === b.line?.text &&
    a.line?.pause === b.line?.pause &&
    a.line?.duration === b.line?.duration &&
    a.next?.time === b.next?.time &&
    a.next?.text === b.next?.text &&
    a.offset === b.offset
  );
}

function useActiveLyric(urn: string | null): ActiveLyric {
  const lyricsOpen = useSlice('ui.shell', (s) => s?.lyrics_open ?? false);
  const activeIndex = useSlice('lyrics.active', (a) =>
    !lyricsOpen && a?.track === urn ? (a.line ?? -1) : -1,
  );
  return useSlice(
    (urn ? `lyrics:${urn}` : 'lyrics:') as `lyrics:${string}`,
    (entry): ActiveLyric => {
      if (!urn || lyricsOpen || !entry || activeIndex < 0) return { offset: 0 };
      const lines = entry.lines;
      const line = lines[activeIndex];
      if (!line || (!line.pause && !line.text.trim())) return { offset: entry.offset };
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

const LitLine = memo(function LitLine({ line, className }: { line: LyricLine; className: string }) {
  const ref = useRef<HTMLParagraphElement | null>(null);
  const gates = usePerfGates();
  const hidden = useMobilePlayerOpen();
  const chars = Array.from(line.text);

  useEffect(() => {
    const el = ref.current;
    if (!el || hidden || chars.length === 0) return;
    const spans = el.children;
    if (gates.light || gates.reduced) {
      for (let i = 0; i < spans.length; i += 1) spans[i]?.classList.add('is-lit');
      return;
    }
    let lastLit = -1;
    const paint = () => {
      const clock = store.get('player.clock') as PlayerClock | undefined;
      const pos = extrapolatePosition(clock, 0);
      const progress = lineProgress(line.marks, pos);
      const lit = Math.ceil(chars.length * progress);
      if (lit !== lastLit) {
        for (let i = 0; i < spans.length; i += 1) {
          spans[i]?.classList.toggle('is-lit', i < lit);
        }
        lastLit = lit;
      }
    };
    return startVisibleRaf(paint, { onShow: paint });
  }, [line.marks, chars.length, gates.light, gates.reduced, hidden]);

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

const PauseLine = memo(function PauseLine({
  line,
  className,
}: {
  line: LyricLine;
  className: string;
}) {
  const ref = useRef<HTMLSpanElement | null>(null);
  const hidden = useMobilePlayerOpen();

  useEffect(() => {
    const el = ref.current;
    if (!el || hidden) return;
    let last = -1;
    const paint = () => {
      const clock = store.get('player.clock') as PlayerClock | undefined;
      const pos = extrapolatePosition(clock, 0);
      const progress = lineProgress(line.marks, pos);
      if (Math.abs(progress - last) < 0.002) return;
      last = progress;
      el.style.transform = `scaleX(${Math.max(0, Math.min(1, progress)).toFixed(4)})`;
    };
    return startVisibleRaf(paint, { onShow: paint });
  }, [line.marks, hidden]);

  return (
    <div data-ui="deck-lyric-pause" className={`deck-lyric-in dk-pause ${className}`}>
      <span className="dk-pause__mark">{PAUSE_MARKER}</span>
      <span className="dk-pause__track">
        <span ref={ref} className="dk-pause__fill" />
      </span>
    </div>
  );
});

function LyricBody({ line, className }: { line: LyricLine; className: string }) {
  return line.pause ? (
    <PauseLine key={`pause-${line.time}`} line={line} className={className} />
  ) : (
    <LitLine key={line.time} line={line} className={className} />
  );
}

export const LyricCurrent = memo(function LyricCurrent() {
  const urn = useSlice('ui.player_track', (v) => v?.urn ?? null);
  const { line } = useActiveLyric(urn);
  if (!urn) return null;
  return (
    <div
      data-ui="deck-lyric-current"
      data-empty={line ? undefined : 'true'}
      aria-live="polite"
      className="dk-lyric-cur"
    >
      {line && <LyricBody line={line} className="dk-lyric-big" />}
    </div>
  );
});

export const LyricNext = memo(function LyricNext() {
  const urn = useSlice('ui.player_track', (v) => v?.urn ?? null);
  const { next } = useActiveLyric(urn);
  if (!urn) return null;
  return (
    <div data-ui="deck-lyric-next" data-empty={next ? undefined : 'true'} className="dk-lyric-next">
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
  const { line, next } = useActiveLyric(urn);
  if (!urn) return null;
  const empty = !line && !next;
  return (
    <div
      data-ui="deck-lyrics"
      data-empty={empty ? 'true' : undefined}
      aria-live="polite"
      className="dk-lyric-inline"
    >
      {line && (
        <LyricBody
          line={line}
          className={line.pause ? 'dk-lyric-inline__cur dk-pause--inline' : 'dk-lyric-inline__cur'}
        />
      )}
      {next && <p className="dk-lyric-inline__next">{next.text}</p>}
    </div>
  );
});
