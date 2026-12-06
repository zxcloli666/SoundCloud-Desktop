import type { ReactNode } from 'react';
import type { VoiceEntityKind, VoiceIntent, VoiceIslandItem, VoiceToolMark } from '../core/gen/rpc';
import {
  BellIcon,
  CompassIcon,
  DiscIcon,
  DislikeIcon,
  HeartIcon,
  InfoCircleIcon,
  ListMusicIcon,
  ListPlusIcon,
  LyricsIcon,
  MessageCircleIcon,
  MusicNoteIcon,
  NextIcon,
  PauseIcon,
  PlayIcon,
  PrevIcon,
  QueueIcon,
  RadioIcon,
  RepeatIcon,
  SearchIcon,
  SettingsIcon,
  ShuffleIcon,
  SlidersIcon,
  SparklesIcon,
  StarIcon,
  TrashIcon,
  UserIcon,
  UsersIcon,
  VolumeIcon,
  WaveIcon,
} from '../ui';
import {
  VxBrain,
  VxEraser,
  VxFastForward,
  VxGauge,
  VxRewind,
  VxTimer,
  VxUndo,
  VxWand,
} from './icons';

export function kindIcon(kind: VoiceEntityKind, size = 14): ReactNode {
  switch (kind) {
    case 'artist':
      return <UserIcon size={size} />;
    case 'album':
      return <DiscIcon size={size} />;
    case 'playlist':
      return <ListMusicIcon size={size} />;
    default:
      return <MusicNoteIcon size={size} />;
  }
}

export function intentIcon(intent: VoiceIntent, size = 14): ReactNode {
  switch (intent) {
    case 'pause':
    case 'stop':
      return <PauseIcon size={size} />;
    case 'resume':
      return <PlayIcon size={size} />;
    case 'next':
      return <NextIcon size={size} />;
    case 'previous':
      return <PrevIcon size={size} />;
    case 'seek_forward':
    case 'seek_to':
      return <VxFastForward size={size} />;
    case 'seek_backward':
      return <VxRewind size={size} />;
    case 'volume_up':
    case 'volume_down':
    case 'volume_set':
    case 'unmute':
      return <VolumeIcon size={size} />;
    case 'mute':
      return <VolumeIcon size={size} level={0} />;
    case 'like':
    case 'play_likes':
      return <HeartIcon size={size} filled />;
    case 'unlike':
      return <HeartIcon size={size} />;
    case 'shuffle_on':
    case 'shuffle_off':
      return <ShuffleIcon size={size} />;
    case 'repeat_one':
      return <RepeatIcon size={size} one />;
    case 'repeat_all':
    case 'repeat_off':
      return <RepeatIcon size={size} />;
    case 'queue_add':
      return <ListPlusIcon size={size} />;
    case 'now_playing':
      return <WaveIcon size={size} />;
    case 'play_wave':
      return <RadioIcon size={size} />;
    case 'play_similar':
      return <SparklesIcon size={size} />;
    case 'undo':
      return <VxUndo size={size} />;
    case 'help':
      return <InfoCircleIcon size={size} />;
    case 'none':
      return <MessageCircleIcon size={size} />;
    default:
      return <PlayIcon size={size} />;
  }
}

export function itemIcon(item: VoiceIslandItem, size = 14): ReactNode {
  if (item.entity && (item.intent === 'play' || item.intent === 'queue_add')) {
    return kindIcon(item.entity.kind, size);
  }
  return intentIcon(item.intent, size);
}

function toolIcon(tool: string, size: number): ReactNode | null {
  switch (tool) {
    case 'speed':
      return <VxGauge size={size} />;
    case 'search':
      return <SearchIcon size={size} />;
    case 'open_page':
    case 'open_item':
    case 'screen':
    case 'press':
    case 'type_text':
    case 'scroll':
      return <CompassIcon size={size} />;
    case 'play_screen':
      return <PlayIcon size={size} />;
    case 'get_settings':
    case 'set_setting':
    case 'player_buttons':
    case 'player_button':
      return <SettingsIcon size={size} />;
    case 'app_icon':
      return <VxWand size={size} />;
    case 'lyrics':
      return <LyricsIcon size={size} />;
    case 'queue_list':
      return <QueueIcon size={size} />;
    case 'queue_clear':
      return <TrashIcon size={size} />;
    case 'add_to_playlist':
      return <ListPlusIcon size={size} />;
    case 'remember':
      return <VxBrain size={size} />;
    case 'forget':
      return <VxEraser size={size} />;
    case 'sleep_timer':
      return <VxTimer size={size} />;
    case 'effect':
    case 'sound_window':
      return <SlidersIcon size={size} />;
    case 'play_station':
      return <RadioIcon size={size} />;
    case 'dislike':
      return <DislikeIcon size={size} />;
    case 'superlike':
    case 'go_plus_quality':
      return <StarIcon size={size} />;
    case 'together':
    case 'open_rooms':
      return <UsersIcon size={size} />;
    case 'ask_user':
    case 'talk_mode':
      return <MessageCircleIcon size={size} />;
    case 'open_news':
    case 'latest_news':
      return <BellIcon size={size} />;
    default:
      return null;
  }
}

export function markIcon(mark: VoiceToolMark, size = 11): ReactNode {
  if (mark.kind) return kindIcon(mark.kind, size);
  if (mark.intent) return intentIcon(mark.intent, size);
  return toolIcon(mark.tool, size) ?? <PlayIcon size={size} />;
}
