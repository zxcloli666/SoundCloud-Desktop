import { memo, useEffect } from 'react';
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

  const [c1, c2] = resolveGradientColors(tag.gradient);
  const iconSize = compact ? 9 : 11;

  return (
    <span className="sc-tag-group">
      {tag.role && (
        <span
          className={`sc-tag sc-tag--${tag.role}${compact ? ' is-compact' : ''}`}
          title={ROLE_LABELS[tag.role]}
        >
          {tag.role === 'admin' ? (
            <CrownIcon size={iconSize} />
          ) : tag.role === 'moderator' ? (
            <ShieldIcon size={iconSize} />
          ) : (
            <SparklesIcon size={iconSize} />
          )}
          <span>{ROLE_LABELS[tag.role]}</span>
        </span>
      )}
      {tag.customLabel && (
        <span
          className={`sc-tag${compact ? ' is-compact' : ''}`}
          style={{ ['--tag-c1' as string]: c1, ['--tag-c2' as string]: c2 }}
          title={tag.customLabel}
        >
          <SparklesIcon size={iconSize} />
          <span>{tag.customLabel}</span>
        </span>
      )}
    </span>
  );
});
