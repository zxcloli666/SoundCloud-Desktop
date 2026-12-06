import { memo } from 'react';
import type { ImportKind } from '../core/gen/rpc';
import { DiscIcon, FileTextIcon, HeartIcon, MusicNoteIcon, YoutubeIcon } from '../ui';

export const ImportSourceIcon = memo(function ImportSourceIcon({
  kind,
  size = 16,
}: {
  kind: ImportKind | null;
  size?: number;
}) {
  switch (kind) {
    case 'ym_likes':
      return <HeartIcon size={size} />;
    case 'youtube':
      return <YoutubeIcon size={size} />;
    case 'spotify':
      return <MusicNoteIcon size={size} />;
    case 'text':
      return <FileTextIcon size={size} />;
    default:
      return <DiscIcon size={size} />;
  }
});
