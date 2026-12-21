import { memo, useState } from 'react';
import { useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { imageProxyUrl } from '../../ui';
import { accentColor } from './accents';

const RoomSleeveInner = memo(function RoomSleeveInner() {
  const coverRaw = useSlice('ui.chat_room_sleeve', (s) => s?.cover_raw ?? null);
  const accentIndex = useSlice('ui.chat_room_sleeve', (s) => s?.accent_index ?? null);
  const blur = useSlice('ui.chat_room_sleeve', (s) => s?.blur ?? 34);
  const bloom = useSlice('ui.chat_room_sleeve', (s) => s?.bloom ?? true);
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);

  const cover = imageProxyUrl(coverRaw, 't200x200');
  const accent = accentIndex !== null ? accentColor(accentIndex) : null;
  const washed = bloom && blur > 0 && cover && brokenSrc !== cover;

  return (
    <div aria-hidden="true" className="ch-rm-sleeve">
      {washed && (
        <img
          key={cover}
          src={cover}
          alt=""
          onError={() => setBrokenSrc(cover)}
          className="ch-rm-sleeve__img"
          style={{ filter: `blur(${blur}px) saturate(1.5)` }}
        />
      )}
      <div
        className="ch-rm-sleeve__tint"
        style={{
          background: accent
            ? `linear-gradient(160deg, color-mix(in srgb, ${accent} 34%, transparent), transparent 72%)`
            : 'linear-gradient(160deg, var(--color-accent-glow), transparent 70%)',
        }}
      />
      <div className="ch-rm-sleeve__fade" />
    </div>
  );
});

export const RoomSleeve = memo(function RoomSleeve() {
  return (
    <ProfileScope id="chat-room-sleeve">
      <RoomSleeveInner />
    </ProfileScope>
  );
});
