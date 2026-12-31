import type { ReactNode } from 'react';
import type { HotkeyAction } from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';
import {
  DislikeIcon,
  HeartIcon,
  MiniPlayerIcon,
  NextIcon,
  PinIcon,
  PlayIcon,
  PlaylistAddIcon,
  PrevIcon,
  ShieldIcon,
  SlidersIcon,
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
  { id: 'play_pause', labelKey: 'stHkPlayPause', icon: <PlayIcon size={13} /> },
  { id: 'next', labelKey: 'stHkNext', icon: <NextIcon size={13} /> },
  { id: 'prev', labelKey: 'stHkPrev', icon: <PrevIcon size={13} /> },
  { id: 'volume_up', labelKey: 'stHkVolUp', icon: <VolumeIcon size={13} level={80} /> },
  { id: 'volume_down', labelKey: 'stHkVolDown', icon: <VolumeIcon size={13} level={25} /> },
  { id: 'mute', labelKey: 'stHkMute', icon: <VolumeIcon size={13} level={0} /> },
  { id: 'dislike', labelKey: 'dislike', icon: <DislikeIcon size={13} /> },
  { id: 'add_to_playlist', labelKey: 'addToPlaylist', icon: <PlaylistAddIcon size={13} /> },
  { id: 'equalizer', labelKey: 'stHkEqualizer', icon: <SlidersIcon size={13} /> },
  { id: 'like', labelKey: 'stHkLike', icon: <HeartIcon size={13} /> },
  { id: 'seek_forward', labelKey: 'stHkSeekFwd', icon: <NextIcon size={13} /> },
  { id: 'seek_back', labelKey: 'stHkSeekBack', icon: <PrevIcon size={13} /> },
  { id: 'mini_player_toggle', labelKey: 'stHkMiniToggle', icon: <MiniPlayerIcon size={13} /> },
  { id: 'mini_player_mode', labelKey: 'stHkMiniMode', icon: <PinIcon size={13} /> },
  {
    id: 'mini_player_click_through',
    labelKey: 'stHkMiniClickThrough',
    icon: <ShieldIcon size={13} />,
  },
];

export const ACTION_LABEL_MAP: Record<HotkeyAction, MessageKey> = {
  play_pause: 'stHkPlayPause',
  next: 'stHkNext',
  prev: 'stHkPrev',
  volume_up: 'stHkVolUp',
  volume_down: 'stHkVolDown',
  mute: 'stHkMute',
  like: 'stHkLike',
  dislike: 'dislike',
  add_to_playlist: 'addToPlaylist',
  equalizer: 'stHkEqualizer',
  seek_forward: 'stHkSeekFwd',
  seek_back: 'stHkSeekBack',
  mini_player_toggle: 'stHkMiniToggle',
  mini_player_mode: 'stHkMiniMode',
  mini_player_click_through: 'stHkMiniClickThrough',
};
