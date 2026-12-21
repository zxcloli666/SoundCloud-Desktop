import type {
  LyricsEditorView,
  LyricsEntry,
  LyricsPanelView,
  Mark,
  TrackLyricsView,
} from '../core/gen/rpc';
import * as store from '../core/store';

export const PAUSE_MARKER = '♪♪♪';

export type CharCell = {
  ch: string;
  animated: boolean;
};

export function clamp01(v: number): number {
  return Math.max(0, Math.min(1, v));
}

export function lineProgress(marks: ReadonlyArray<Mark>, time: number): number {
  let at = -1;
  for (let i = marks.length - 1; i >= 0; i -= 1) {
    const m = marks[i];
    if (m && m.t <= time) {
      at = i;
      break;
    }
  }
  if (at < 0) return 0;
  const from = marks[at];
  if (!from) return 0;
  const next = marks[at + 1];
  if (!next) return clamp01(from.p);
  if (next.t > from.t) {
    const frac = clamp01((time - from.t) / (next.t - from.t));
    return clamp01(from.p + (next.p - from.p) * frac);
  }
  return clamp01(next.p);
}

function isAnimatedChar(ch: string): boolean {
  return !/^\s$/u.test(ch);
}

export function splitWordGroups(text: string): CharCell[][] {
  const cells = Array.from(text).map((ch) => ({ ch, animated: isAnimatedChar(ch) }));
  const groups: CharCell[][] = [];
  let cur: CharCell[] = [];
  let curKind: boolean | null = null;
  for (const c of cells) {
    if (c.animated !== curKind) {
      if (cur.length > 0) groups.push(cur);
      cur = [c];
      curKind = c.animated;
    } else {
      cur.push(c);
    }
  }
  if (cur.length > 0) groups.push(cur);
  return groups;
}

const offsetFormatters = new Map<string, Intl.NumberFormat>();

function getOffsetFormatter(lang: string): Intl.NumberFormat {
  let fmt = offsetFormatters.get(lang);
  if (!fmt) {
    fmt = new Intl.NumberFormat(lang, {
      style: 'unit',
      unit: 'second',
      unitDisplay: 'short',
      minimumFractionDigits: 1,
      maximumFractionDigits: 1,
      signDisplay: 'exceptZero',
    });
    offsetFormatters.set(lang, fmt);
  }
  return fmt;
}

export function formatLyricsOffset(seconds: number, lang = 'en'): string {
  const rounded = Math.round(seconds * 10) / 10;
  const value = Math.abs(rounded) < 0.05 ? 0 : rounded;
  return getOffsetFormatter(lang).format(value);
}

export function activeSyncedLyricsUrn(): string | null {
  const editor = store.get('ui.lyrics_editor') as LyricsEditorView | undefined;
  if (editor?.tab != null) return null;
  const panel = store.get('ui.lyrics_panel') as LyricsPanelView | undefined;
  let urn: string | null = null;
  let key: string | null = null;
  if (
    panel?.open &&
    panel.right_panel_open &&
    panel.tab === 'lyrics' &&
    panel.urn &&
    panel.lyrics_key
  ) {
    urn = panel.urn;
    key = panel.lyrics_key;
  } else {
    const track = store.get('ui.track_lyrics') as TrackLyricsView | undefined;
    if (track?.open && track.tab === 'lyrics' && track.urn) {
      urn = track.urn;
      key = `lyrics:${track.urn}`;
    }
  }
  if (!urn || !key) return null;
  const entry = store.get(key) as LyricsEntry | undefined;
  return entry?.status === 'synced' ? urn : null;
}
