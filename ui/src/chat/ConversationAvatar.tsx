import { memo, useState } from 'react';
import { usePageVisible, useSlice } from '../core';
import type { ConversationKind, MemberRole } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  Avatar,
  BookmarkIcon,
  CrownIcon,
  GlobeIcon,
  MegaphoneIcon,
  RadioIcon,
  ShieldIcon,
  SparklesIcon,
} from '../ui';
import { STAR_CHAT_ID } from './format';

function initials(name: string): string {
  const words = name.trim().split(/\s+/).filter(Boolean);
  return words
    .slice(0, 2)
    .map((word) => Array.from(word)[0] ?? '')
    .join('')
    .toUpperCase();
}

export const PublicMark = memo(function PublicMark({
  size,
  live = false,
}: {
  size: number;
  live?: boolean;
}) {
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const pulse = live && visible && perf === 'beauty';

  return (
    <span
      data-ui="chat-public-mark"
      className="ch-av-tile ch-av-tile--accent ch-av-tile--sq"
      style={{
        width: size,
        height: size,
        boxShadow: perf === 'beauty' ? '0 6px 18px var(--color-accent-glow)' : undefined,
      }}
    >
      {pulse && <span aria-hidden="true" className="ch-puck__pulse" />}
      <GlobeIcon size={Math.round(size * 0.46)} />
    </span>
  );
});

export const StaffMark = memo(function StaffMark({
  role,
  size = 13,
}: {
  role: MemberRole;
  size?: number;
}) {
  const t = useT();
  if (role === 'owner') {
    return (
      <span
        title={t('chPubRoleOwner')}
        style={{ color: 'rgb(var(--warn))', display: 'inline-flex' }}
      >
        <CrownIcon size={size} />
      </span>
    );
  }
  if (role === 'admin') {
    return (
      <span
        title={t('chPubRoleMod')}
        style={{ color: 'rgb(var(--info-hi))', display: 'inline-flex' }}
      >
        <ShieldIcon size={size} />
      </span>
    );
  }
  return null;
});

export const StarMark = memo(function StarMark({ size }: { size: number }) {
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  return (
    <span
      data-ui="chat-star-mark"
      className="ch-av-tile ch-av-tile--star ch-av-tile--sq"
      style={{
        width: size,
        height: size,
        boxShadow: perf === 'beauty' ? '0 4px 14px rgba(236, 72, 153, 0.28)' : undefined,
      }}
    >
      <SparklesIcon size={Math.round(size * 0.46)} />
    </span>
  );
});

export const ConversationAvatar = memo(function ConversationAvatar({
  id,
  kind,
  src,
  name,
  size,
}: {
  id?: string;
  kind: ConversationKind | 'news';
  src: string | null;
  name: string;
  size: number;
}) {
  const glyph = Math.round(size * 0.44);
  const [broken, setBroken] = useState<string | null>(null);

  if (id === STAR_CHAT_ID) return <StarMark size={size} />;

  if (kind === 'news') {
    return (
      <div
        className="ch-av-tile ch-av-tile--news ch-av-tile--sq"
        style={{ width: size, height: size }}
      >
        <MegaphoneIcon size={glyph} />
      </div>
    );
  }
  if (kind === 'self') {
    return (
      <div className="ch-av-tile ch-av-tile--accent" style={{ width: size, height: size }}>
        <BookmarkIcon size={glyph} />
      </div>
    );
  }
  if (kind === 'public') return <PublicMark size={size} />;
  if (kind === 'room') {
    return (
      <div className="ch-av-tile" style={{ width: size, height: size }}>
        <RadioIcon size={glyph} />
      </div>
    );
  }
  if (kind === 'direct') return <Avatar src={src} alt={name} size={size} />;
  if (src && broken !== src) {
    return (
      <img
        src={src}
        alt={name}
        loading="lazy"
        decoding="async"
        onError={() => setBroken(src)}
        className="ch-av-img"
        style={{ width: size, height: size }}
      />
    );
  }
  return (
    <div
      className="ch-av-init"
      style={{ width: size, height: size, fontSize: Math.round(size * 0.36) }}
    >
      {initials(name)}
    </div>
  );
});
