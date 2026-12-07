import { memo } from 'react';
import type { Embed } from '../../core/gen/rpc';
import { PlaylistEmbed } from './PlaylistEmbed';
import { RoomInviteEmbed } from './RoomInviteEmbed';
import { TrackEmbed } from './TrackEmbed';
import { UserEmbed } from './UserEmbed';

export const EmbedCard = memo(function EmbedCard({
  embed,
  compact = false,
  onRemove,
}: {
  embed: Embed;
  compact?: boolean;
  onRemove?: () => void;
}) {
  switch (embed.kind) {
    case 'track':
      return <TrackEmbed embed={embed} compact={compact} onRemove={onRemove} />;
    case 'playlist':
      return <PlaylistEmbed embed={embed} compact={compact} onRemove={onRemove} />;
    case 'user':
      return <UserEmbed embed={embed} compact={compact} onRemove={onRemove} />;
    case 'room_invite':
      return <RoomInviteEmbed embed={embed} compact={compact} onRemove={onRemove} />;
  }
});
