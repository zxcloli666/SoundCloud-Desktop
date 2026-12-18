import { type CSSProperties, memo, type ReactNode, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { TagRole, UserTagView } from '../core/gen/rpc';
import { CrownIcon, ShieldIcon, SparklesIcon } from '../ui';
import './tags.css';

const pendingBatch = new Set<string>();
let batchTimer: number | null = null;

function queueFetch(id: string) {
  if (!id || pendingBatch.has(id)) return;
  pendingBatch.add(id);
  if (batchTimer !== null) return;
  batchTimer = window.setTimeout(() => {
    batchTimer = null;
    const urns = Array.from(pendingBatch).slice(0, 100);
    pendingBatch.clear();
    if (urns.length > 0) {
      void rpc('ui.tags_fetch', { urns }).catch(() => {});
    }
  }, 60);
}

export function normalizeTagUserId(urn: string): string {
  const parts = urn.split(':');
  return (parts[parts.length - 1] ?? urn).trim();
}

const ROLE_LABELS: Record<TagRole, string> = {
  developer: 'Разработчик',
  moderator: 'Модератор',
  admin: 'Администратор',
};

const DEFAULT_COLORS: [string, string] = ['#38bdf8', '#a855f7'];

const PRESET_COLORS: Record<string, [string, string]> = {
  aurora: DEFAULT_COLORS,
  sunset: ['#ff6b4a', '#f59e0b'],
  cyber: ['#06b6d4', '#ec4899'],
  neon: ['#22c55e', '#14b8a6'],
  flame: ['#ef4444', '#f97316'],
  ocean: ['#3b82f6', '#06b6d4'],
  royal: ['#8b5cf6', '#ec4899'],
  void: ['#64748b', '#334155'],
};

function Xmas26Icon({ size }: { size: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      aria-hidden="true"
    >
      <path d="M8 1.5v13M1.5 8h13M3.4 3.4l9.2 9.2M12.6 3.4l-9.2 9.2" />
    </svg>
  );
}

interface SpecialTagDef {
  className: string;
  renderIcon: (size: number) => ReactNode;
}

export const SPECIAL_TAG_STYLES: Record<string, SpecialTagDef> = {
  xmas26: {
    className: 'sc-tag--xmas26',
    renderIcon: (size) => <Xmas26Icon size={size} />,
  },
};

function resolveGradientColors(gradient: string | null | undefined): [string, string] {
  if (!gradient) return DEFAULT_COLORS;
  if (gradient.startsWith('custom:')) {
    const [c1, c2] = gradient.slice('custom:'.length).split(',');
    if (c1 && c2) return [c1, c2];
  }
  return PRESET_COLORS[gradient] ?? DEFAULT_COLORS;
}

export function useUserTag(userId: string | null | undefined): UserTagView | null {
  const id = userId ? normalizeTagUserId(userId) : '';
  const tag = useSlice('ui.user_tags', (v) => (id ? (v?.tags[id] ?? null) : null));
  const hasEntry = useSlice('ui.user_tags', (v) => (id ? id in (v?.tags ?? {}) : true));

  useEffect(() => {
    if (id && !hasEntry) {
      queueFetch(id);
    }
  }, [id, hasEntry]);

  return tag;
}

export const CustomTagPill = memo(function CustomTagPill({
  label,
  gradient,
  style,
  compact = false,
}: {
  label: string;
  gradient?: string | null;
  style?: string | null;
  compact?: boolean;
}) {
  const iconSize = compact ? 9 : 11;
  const special = style ? SPECIAL_TAG_STYLES[style] : undefined;
  if (special) {
    return (
      <span
        className={`sc-tag ${special.className}${compact ? ' is-compact' : ''}`}
        data-ui="user-tag"
      >
        {special.renderIcon(iconSize)}
        <span>{label}</span>
      </span>
    );
  }
  const [c1, c2] = resolveGradientColors(gradient);
  return (
    <span
      className={compact ? 'sc-tag is-compact' : 'sc-tag'}
      data-ui="user-tag"
      style={{ '--tag-c1': c1, '--tag-c2': c2 } as CSSProperties}
    >
      <SparklesIcon size={iconSize} />
      <span>{label}</span>
    </span>
  );
});

export const UserTagBadge = memo(function UserTagBadge({
  userId,
  tag: directTag,
  compact = false,
}: {
  userId?: string | null;
  tag?: UserTagView | null;
  compact?: boolean;
}) {
  const fetched = useUserTag(directTag ? null : userId);
  const tag = directTag ?? fetched;
  if (!tag || (!tag.role && !tag.customLabel)) return null;

  const iconSize = compact ? 9 : 11;

  return (
    <span className="sc-tag-group">
      {tag.role && (
        <span
          className={`sc-tag sc-tag--${tag.role}${compact ? ' is-compact' : ''}`}
          data-ui="user-tag"
        >
          {tag.role === 'admin' ? <CrownIcon size={iconSize} /> : <ShieldIcon size={iconSize} />}
          <span>{ROLE_LABELS[tag.role]}</span>
        </span>
      )}
      {tag.customLabel && (
        <CustomTagPill
          label={tag.customLabel}
          gradient={tag.gradient}
          style={tag.style}
          compact={compact}
        />
      )}
    </span>
  );
});
