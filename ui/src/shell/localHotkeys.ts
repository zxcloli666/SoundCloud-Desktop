import type { MessageKey } from '../i18n';

export type LocalHotkeyGroup = 'playback' | 'navigation' | 'panels';

export type LocalHotkeyDef = {
  id: string;
  label: MessageKey;
  group: LocalHotkeyGroup;
  defaultCombo: string;
  altCombo?: string;
};

const MOD_CODES = new Set([
  'ControlLeft',
  'ControlRight',
  'AltLeft',
  'AltRight',
  'ShiftLeft',
  'ShiftRight',
  'MetaLeft',
  'MetaRight',
  'OSLeft',
  'OSRight',
]);

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);
const MOD_LABEL = IS_MAC ? '⌘' : 'Ctrl';
const ALT_LABEL = IS_MAC ? '⌥' : 'Alt';

export const LOCAL_HOTKEYS: ReadonlyArray<LocalHotkeyDef> = [
  { id: 'play', label: 'kbPlayPause', group: 'playback', defaultCombo: 'Space', altCombo: 'KeyK' },
  { id: 'back', label: 'kbSeekBack', group: 'playback', defaultCombo: 'ArrowLeft' },
  { id: 'fwd', label: 'kbSeekForward', group: 'playback', defaultCombo: 'ArrowRight' },
  { id: 'prev', label: 'kbPrevTrack', group: 'playback', defaultCombo: 'KeyP' },
  { id: 'next', label: 'kbNextTrack', group: 'playback', defaultCombo: 'KeyN' },
  { id: 'shuffle', label: 'kbShuffle', group: 'playback', defaultCombo: 'KeyS' },
  { id: 'repeat', label: 'kbRepeat', group: 'playback', defaultCombo: 'KeyR' },
  { id: 'loop', label: 'kbAbLoop', group: 'playback', defaultCombo: 'KeyB' },
  { id: 'volUp', label: 'kbVolumeUp', group: 'playback', defaultCombo: 'ArrowUp' },
  { id: 'volDown', label: 'kbVolumeDown', group: 'playback', defaultCombo: 'ArrowDown' },
  { id: 'mute', label: 'kbMute', group: 'playback', defaultCombo: 'KeyM' },
  { id: 'dislike', label: 'dislike', group: 'playback', defaultCombo: 'KeyD' },
  { id: 'addToPlaylist', label: 'addToPlaylist', group: 'playback', defaultCombo: 'KeyA' },
  { id: 'search', label: 'kbSearch', group: 'navigation', defaultCombo: 'Slash' },
  { id: 'equalizer', label: 'kbEqualizer', group: 'panels', defaultCombo: 'KeyE' },
  { id: 'queue', label: 'kbQueue', group: 'panels', defaultCombo: 'KeyQ' },
  { id: 'lyrics', label: 'kbLyrics', group: 'panels', defaultCombo: 'KeyL' },
  { id: 'lyPrev', label: 'kbLyricsEarlier', group: 'panels', defaultCombo: 'Comma' },
  { id: 'lyNext', label: 'kbLyricsLater', group: 'panels', defaultCombo: 'Period' },
  { id: 'sidebar', label: 'kbSidebar', group: 'panels', defaultCombo: 'BracketLeft' },
];

let recordingLocalHotkey = false;

export function setRecordingLocalHotkey(active: boolean) {
  recordingLocalHotkey = active;
}

export function isRecordingLocalHotkey(): boolean {
  return recordingLocalHotkey;
}

export function resolveLocalHotkey(
  def: LocalHotkeyDef,
  overrides: Record<string, string> | undefined,
): string {
  if (overrides && Object.hasOwn(overrides, def.id)) {
    return overrides[def.id] ?? '';
  }
  return def.defaultCombo;
}

export function eventToLocalCombo(e: KeyboardEvent): string | null {
  if (!e.code || MOD_CODES.has(e.code)) return null;
  const parts: string[] = [];
  if (e.ctrlKey || e.metaKey) parts.push('Mod');
  if (e.altKey) parts.push('Alt');
  if (e.shiftKey) parts.push('Shift');
  parts.push(e.code);
  return parts.join('+');
}

export function matchesLocalCombo(e: KeyboardEvent, combo: string): boolean {
  if (!combo) return false;
  const parts = combo.split('+');
  const code = parts[parts.length - 1];
  if (!code || e.code !== code) return false;
  const wantMod = parts.includes('Mod') || parts.includes('Control') || parts.includes('Super');
  const wantAlt = parts.includes('Alt');
  const wantShift = parts.includes('Shift');
  const hasMod = e.ctrlKey || e.metaKey;
  if (hasMod !== wantMod || e.altKey !== wantAlt) return false;
  const allowShiftForArrows =
    !wantShift &&
    (code === 'ArrowLeft' || code === 'ArrowRight' || code === 'ArrowUp' || code === 'ArrowDown');
  if (!allowShiftForArrows && e.shiftKey !== wantShift) return false;
  return true;
}

const CODE_LABELS: Record<string, string> = {
  Space: 'Space',
  ArrowLeft: '←',
  ArrowRight: '→',
  ArrowUp: '↑',
  ArrowDown: '↓',
  Slash: '/',
  Comma: ',',
  Period: '.',
  BracketLeft: '[',
  BracketRight: ']',
  Backslash: '\\',
  Minus: '-',
  Equal: '=',
  Semicolon: ';',
  Quote: "'",
  Backquote: '`',
  Escape: 'Esc',
};

export function comboToCaps(combo: string): string[] {
  if (!combo) return [];
  return combo.split('+').map((part) => {
    if (part === 'Mod' || part === 'Control' || part === 'Super') return MOD_LABEL;
    if (part === 'Alt') return ALT_LABEL;
    if (part === 'Shift') return 'Shift';
    if (CODE_LABELS[part]) return CODE_LABELS[part]!;
    if (part.startsWith('Key') && part.length === 4) return part.slice(3);
    if (part.startsWith('Digit') && part.length === 6) return part.slice(5);
    return part;
  });
}
