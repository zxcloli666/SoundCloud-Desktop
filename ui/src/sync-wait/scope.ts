export type WaitScope = 'likes' | 'playlists' | 'followings' | 'tracks';

export type WaitShape = 'rows' | 'covers' | 'avatars';

export const SHAPE_OF: Record<WaitScope, WaitShape> = {
  likes: 'rows',
  tracks: 'rows',
  playlists: 'covers',
  followings: 'avatars',
};

export function clockText(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = String(total % 60).padStart(2, '0');
  if (hours === 0) return `${minutes}:${seconds}`;
  return `${hours}:${String(minutes).padStart(2, '0')}:${seconds}`;
}

export function helpUrl(page: string, lang: string): string {
  return lang.startsWith('ru')
    ? `https://docs.scnative.dev/${page}`
    : `https://docs.scnative.dev/en/${page}`;
}
