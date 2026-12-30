import { type MouseEvent, memo } from 'react';
import type { LyricLine } from '../core/gen/rpc';
import { PAUSE_MARKER, splitWordGroups } from './marks';

export const SyncedLineRow = memo(function SyncedLineRow({
  line,
  perChar,
  onPick,
}: {
  line: LyricLine;
  perChar: boolean;
  onPick: (time: number) => void;
}) {
  function pick(event: MouseEvent<HTMLButtonElement>) {
    const selection = window.getSelection();
    if (
      event.detail &&
      selection &&
      !selection.isCollapsed &&
      selection.containsNode(event.currentTarget, true)
    )
      return;
    onPick(line.time);
  }
  if (line.pause) {
    return (
      <div
        data-ui="lyrics-line"
        className="lyric-line lyric-pause"
        style={{ ['--pause-duration' as string]: `${line.duration ?? 2}s` }}
      >
        <span className="note-gradient-text">{PAUSE_MARKER}</span>
        <div className="lyric-pause-track">
          <div className="lyric-pause-bar" />
        </div>
      </div>
    );
  }
  if (!perChar) {
    return (
      <button type="button" data-ui="lyrics-line" className="lyric-line" onClick={pick}>
        <span className="lyric-fill">{line.text}</span>
      </button>
    );
  }
  const groups = splitWordGroups(line.text);
  let animatedIndex = 0;
  return (
    <button type="button" data-ui="lyrics-line" className="lyric-line" onClick={pick}>
      <span className="lyric-fill">
        {groups.map((group, gi) => {
          const first = group[0];
          if (!first) return null;
          if (!first.animated) {
            return <span key={gi}>{group.map((c) => c.ch).join('')}</span>;
          }
          return (
            <span key={gi} className="lyric-word">
              {group.map((c, ci) => {
                const idx = animatedIndex;
                animatedIndex += 1;
                return (
                  <span key={ci} className="lyric-char" data-char-index={idx}>
                    {c.ch}
                  </span>
                );
              })}
            </span>
          );
        })}
      </span>
    </button>
  );
});

export const PlainLyricsView = memo(function PlainLyricsView({
  text,
  variant = 'panel',
}: {
  text: string;
  variant?: 'panel' | 'compact';
}) {
  const fadeCls = variant === 'compact' ? 'ly-fade ly-fade--compact' : 'ly-fade ly-fade--panel';
  return (
    <div className={fadeCls}>
      <div className={variant === 'compact' ? 'ly-plain ly-plain--compact' : 'ly-plain'}>
        <div className="ly-plain__text">{text}</div>
      </div>
    </div>
  );
});
