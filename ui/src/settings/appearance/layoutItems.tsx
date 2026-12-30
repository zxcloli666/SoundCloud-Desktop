import type { ReactNode } from 'react';
import type { LayoutScope } from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';
import {
  ActivityIcon,
  AudioLinesIcon,
  BanIcon,
  BookmarkIcon,
  ChartBarIcon,
  ChatsIcon,
  ClockIcon,
  CompassIcon,
  DiscIcon,
  DislikeIcon,
  DownloadIcon,
  EllipsisIcon,
  HardDriveIcon,
  HeartIcon,
  HomeIcon,
  LibraryIcon,
  ListMusicIcon,
  LyricsIcon,
  MicIcon,
  MomentsIcon,
  PaletteIcon,
  PlaylistAddIcon,
  QualityIcon,
  QueueIcon,
  RepeatIcon,
  SearchIcon,
  ShuffleIcon,
  SlidersIcon,
  SparklesIcon,
  StarIcon,
  UsersIcon,
  VolumeIcon,
  WaveIcon,
  ZapIcon,
} from '../../ui';

export type LayoutItemMeta = { icon: ReactNode; label: MessageKey };

const SIDEBAR: Record<string, LayoutItemMeta> = {
  home: { icon: <HomeIcon size={15} />, label: 'navHome' },
  moments: { icon: <MomentsIcon size={15} />, label: 'navMoments' },
  search: { icon: <SearchIcon size={15} />, label: 'navSearch' },
  discover: { icon: <CompassIcon size={15} />, label: 'navDiscover' },
  library: { icon: <LibraryIcon size={15} />, label: 'navLibrary' },
  chats: { icon: <ChatsIcon size={15} />, label: 'navChats' },
  style: { icon: <PaletteIcon size={15} />, label: 'styleProfileButton' },
  offline: { icon: <DownloadIcon size={15} />, label: 'navOffline' },
};

const QUICK: Record<string, LayoutItemMeta> = {
  history: { icon: <ClockIcon size={15} />, label: 'quickHistory' },
  likes: { icon: <HeartIcon size={15} />, label: 'quickLikes' },
  superlikes: { icon: <StarIcon size={15} filled={false} />, label: 'quickSuperlikes' },
  playlists: { icon: <ListMusicIcon size={15} />, label: 'quickPlaylists' },
  following: { icon: <UsersIcon size={15} />, label: 'quickFollowing' },
  stats: { icon: <ActivityIcon size={15} />, label: 'quickStats' },
  dislikes: { icon: <DislikeIcon size={15} />, label: 'quickDislikes' },
  rest: { icon: <EllipsisIcon size={15} />, label: 'sidebarMore' },
};

const LIBRARY: Record<string, LayoutItemMeta> = {
  fresh: { icon: <SparklesIcon size={15} />, label: 'apLibraryFresh' },
  continue: { icon: <ClockIcon size={15} />, label: 'apLibraryContinue' },
  stats: { icon: <ChartBarIcon size={15} />, label: 'apStatsTeaserTitle' },
  playlists: { icon: <ListMusicIcon size={15} />, label: 'apLibraryYourPlaylists' },
  likedPlaylists: { icon: <BookmarkIcon size={15} />, label: 'apLibraryLikedPlaylists' },
  likedAlbums: { icon: <DiscIcon size={15} />, label: 'apLibraryLikedAlbums' },
  local: { icon: <HardDriveIcon size={15} />, label: 'apLocalLibraryTitle' },
  artists: { icon: <UsersIcon size={15} />, label: 'apLibraryArtists' },
  superlikes: { icon: <StarIcon size={15} filled={false} />, label: 'quickSuperlikes' },
  likes: { icon: <HeartIcon size={15} />, label: 'apLibraryLikedTracks' },
  dislikes: { icon: <DislikeIcon size={15} />, label: 'quickDislikes' },
};

const HOME: Record<string, LayoutItemMeta> = {
  river: { icon: <AudioLinesIcon size={15} />, label: 'apLayoutRiver' },
  activity: { icon: <ActivityIcon size={15} />, label: 'apHomeActivity' },
  moments: { icon: <MomentsIcon size={15} />, label: 'apStationMoments' },
  shelf: { icon: <HeartIcon size={15} />, label: 'apHomeShelf' },
  releases: { icon: <SparklesIcon size={15} />, label: 'apReleasesTitle' },
  superlikes: { icon: <StarIcon size={15} filled={false} />, label: 'quickSuperlikes' },
  likes: { icon: <HeartIcon size={15} />, label: 'apLibraryLikedTracks' },
  recommended: { icon: <SparklesIcon size={15} />, label: 'apHomeRecommended' },
};

const STATIONS: Record<string, LayoutItemMeta> = {
  wave: { icon: <AudioLinesIcon size={15} />, label: 'apStationWave' },
  same_vibe: { icon: <SparklesIcon size={15} />, label: 'apStationSameVibe' },
  deep_cuts: { icon: <WaveIcon size={15} />, label: 'apStationDeepCuts' },
  adjacent: { icon: <UsersIcon size={15} />, label: 'apStationAdjacent' },
  top_artists: { icon: <HeartIcon size={15} />, label: 'apStationTopArtists' },
  fresh_drops: { icon: <ZapIcon size={15} />, label: 'apStationFreshDrops' },
  discover: { icon: <CompassIcon size={15} />, label: 'apStationDiscover' },
};

const PLAYER: Record<string, LayoutItemMeta> = {
  like: { icon: <HeartIcon size={15} />, label: 'apPlayerLike' },
  dislike: { icon: <DislikeIcon size={15} />, label: 'apPlayerDislike' },
  addToPlaylist: { icon: <PlaylistAddIcon size={15} />, label: 'apPlayerAddToPlaylist' },
  album: { icon: <DiscIcon size={15} />, label: 'apPlayerAlbum' },
  block: { icon: <BanIcon size={15} />, label: 'apBlockTitle' },
  quality: { icon: <QualityIcon size={15} />, label: 'apPlayerQuality' },
  more: { icon: <EllipsisIcon size={15} />, label: 'apPlayerMore' },
  shuffle: { icon: <ShuffleIcon size={15} />, label: 'shuffle' },
  repeat: { icon: <RepeatIcon size={15} />, label: 'repeat' },
  together: { icon: <UsersIcon size={15} />, label: 'apPlayerTogether' },
  mic: { icon: <MicIcon size={15} />, label: 'apPlayerMic' },
  sound: { icon: <SlidersIcon size={15} />, label: 'apPlayerSound' },
  lyrics: { icon: <LyricsIcon size={15} />, label: 'apPlayerLyrics' },
  queue: { icon: <QueueIcon size={15} />, label: 'queue' },
  volume: { icon: <VolumeIcon size={15} />, label: 'apPlayerVolume' },
};

const FALLBACK: LayoutItemMeta = { icon: <EllipsisIcon size={15} />, label: 'sidebarMore' };

export function layoutItemMeta(scope: LayoutScope, id: string): LayoutItemMeta {
  if (scope === 'sidebar') return SIDEBAR[id] ?? FALLBACK;
  if (scope === 'quick') return QUICK[id] ?? FALLBACK;
  if (scope === 'library') return LIBRARY[id] ?? FALLBACK;
  if (scope === 'home') return HOME[id] ?? FALLBACK;
  if (scope === 'stations') return STATIONS[id] ?? FALLBACK;
  return PLAYER[id] ?? FALLBACK;
}
