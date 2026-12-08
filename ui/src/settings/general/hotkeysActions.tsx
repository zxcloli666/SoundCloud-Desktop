import type { ReactNode } from 'react';
import type { HotkeyAction } from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';
import {
  HeartIcon,
  MiniPlayerIcon,
  NextIcon,
  PinIcon,
  PlayIcon,
  PrevIcon,
  ShieldIcon,
  VolumeIcon,
} from '../../ui';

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

export function eventToAccelerator(e: KeyboardEvent): string | null {
  if (!e.code || MOD_CODES.has(e.code)) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push('Control');
  if (e.altKey) parts.push('Alt');
  if (e.shiftKey) parts.push('Shift');
  if (e.metaKey) parts.push('Super');
  parts.push(e.code);
  return parts.join('+');
}

export const HOTKEY_ACTIONS: ReadonlyArray<{
  id: HotkeyAction;
  labelKey: MessageKey;
  icon: ReactNode;
}> = [
  { id: 'playPause', labelKey: 'stHkPlayPause', icon: <PlayIcon size={13} /> },
  { id: 'next', labelKey: 'stHkNext', icon: <NextIcon size={13} /> },
  { id: 'prev', labelKey: 'stHkPrev', icon: <PrevIcon size={13} /> },
  { id: 'volumeUp', labelKey: 'stHkVolUp', icon: <VolumeIcon size={13} level={80} /> },
  { id: 'volumeDown', labelKey: 'stHkVolDown', icon: <VolumeIcon size={13} level={25} /> },
  { id: 'mute', labelKey: 'stHkMute', icon: <VolumeIcon size={13} level={0} /> },
  { id: 'like', labelKey: 'stHkLike', icon: <HeartIcon size={13} /> },
  { id: 'seekForward', labelKey: 'stHkSeekFwd', icon: <NextIcon size={13} /> },
  { id: 'seekBack', labelKey: 'stHkSeekBack', icon: <PrevIcon size={13} /> },
  { id: 'miniPlayerToggle', labelKey: 'stHkMiniToggle', icon: <MiniPlayerIcon size={13} /> },
  { id: 'miniPlayerMode', labelKey: 'stHkMiniMode', icon: <PinIcon size={13} /> },
  {
    id: 'miniPlayerClickThrough',
    labelKey: 'stHkMiniClickThrough',
    icon: <ShieldIcon size={13} />,
  },
];

export const ACTION_LABEL_MAP: Record<HotkeyAction, MessageKey> = {
  playPause: 'stHkPlayPause',
  next: 'stHkNext',
  prev: 'stHkPrev',
  volumeUp: 'stHkVolUp',
  volumeDown: 'stHkVolDown',
  mute: 'stHkMute',
  like: 'stHkLike',
  seekForward: 'stHkSeekFwd',
  seekBack: 'stHkSeekBack',
  miniPlayerToggle: 'stHkMiniToggle',
  miniPlayerMode: 'stHkMiniMode',
  miniPlayerClickThrough: 'stHkMiniClickThrough',
};
