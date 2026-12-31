import { type CSSProperties, memo, type ReactNode, useEffect } from 'react';
import { isPageVisible, rpc, startVisibleInterval, useSlice } from '../core';
import type { UserTagView } from '../core/gen/rpc';
import { CrownIcon, SparklesIcon } from '../ui';
import { resolveTagGradientColors } from './tagStyles';
import './tags.css';

const TAG_REFRESH_MS = 90_000;
const BATCH_DELAY_MS = 60;
const MAX_BATCH_URNS = 100;

const pendingBatch = new Set<string>();
const watchedCounts = new Map<string, number>();
let batchTimer: number | null = null;
let stopRefreshLoop: (() => void) | null = null;

function dispatchBatches(urns: string[]) {
  for (let i = 0; i < urns.length; i += MAX_BATCH_URNS) {
    const chunk = urns.slice(i, i + MAX_BATCH_URNS);
    if (chunk.length > 0) {
      void rpc('ui.tags_fetch', { urns: chunk }).catch(() => {});
    }
  }
}

function queueFetch(id: string) {
  if (!id || pendingBatch.has(id)) return;
  pendingBatch.add(id);
  if (batchTimer !== null) return;
  batchTimer = window.setTimeout(() => {
    batchTimer = null;
    const urns = Array.from(pendingBatch);
    pendingBatch.clear();
    if (isPageVisible()) dispatchBatches(urns.filter((id) => watchedCounts.has(id)));
  }, BATCH_DELAY_MS);
}

function refreshWatched() {
  if (watchedCounts.size === 0) return;
  dispatchBatches(Array.from(watchedCounts.keys()));
}

function watchUserTag(id: string): () => void {
  const next = (watchedCounts.get(id) ?? 0) + 1;
  watchedCounts.set(id, next);
  if (watchedCounts.size === 1 && !stopRefreshLoop) {
    stopRefreshLoop = startVisibleInterval(refreshWatched, TAG_REFRESH_MS, {
      onShow: refreshWatched,
    });
  }
  queueFetch(id);
  return () => {
    const cur = watchedCounts.get(id) ?? 0;
    if (cur <= 1) {
      watchedCounts.delete(id);
    } else {
      watchedCounts.set(id, cur - 1);
    }
    if (watchedCounts.size === 0 && stopRefreshLoop) {
      stopRefreshLoop();
      stopRefreshLoop = null;
    }
  };
}

export function normalizeTagUserId(urn: string): string {
  const parts = urn.split(':');
  return (parts[parts.length - 1] ?? urn).trim();
}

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

function PrismIcon({ size }: { size: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M8 1.5 14 8 8 14.5 2 8Z" />
      <path d="M8 1.5v13" />
    </svg>
  );
}

function EmberIcon({ size }: { size: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
      <path d="M8.7 1.4c.2 2.2-1.4 3.3-2.2 4.6-.7 1.1-.8 2.4-.1 3.4.3-.9.9-1.5 1.7-1.9-.1 1.4.8 2.4 1.2 3.3.3.7.2 1.7-.4 2.4 2.3-.7 3.8-2.9 3.6-5.4-.2-2.6-1.9-4.7-3.8-6.4Z" />
      <path d="M5.7 5.6C3.9 7.1 3 9 3.4 11c.4 1.8 1.9 3.2 3.8 3.5-1.1-.9-1.5-2.2-1.1-3.5.3-1.1 1-1.8 1.3-2.8-1 .2-1.7-.7-1.7-2.6Z" />
    </svg>
  );
}

function GlitchIcon({ size }: { size: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
      <path d="M9.4 1.5 3.6 9h4.1l-1.1 5.5L12.4 7H8.3l1.1-5.5Z" />
    </svg>
  );
}

function MythicVoidIcon({ size }: { size: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      aria-hidden="true"
    >
      <circle cx="8" cy="8" r="3" fill="currentColor" />
      <ellipse cx="8" cy="8" rx="6.5" ry="2.8" transform="rotate(-24 8 8)" />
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
  holo: {
    className: 'sc-tag--holo',
    renderIcon: (size) => <SparklesIcon size={size} />,
  },
  prism: {
    className: 'sc-tag--prism',
    renderIcon: (size) => <PrismIcon size={size} />,
  },
  ember: {
    className: 'sc-tag--ember',
    renderIcon: (size) => <EmberIcon size={size} />,
  },
  cyber_glitch: {
    className: 'sc-tag--cyber_glitch',
    renderIcon: (size) => <GlitchIcon size={size} />,
  },
  legendary_gold: {
    className: 'sc-tag--legendary_gold',
    renderIcon: (size) => <CrownIcon size={size} />,
  },
  mythic_void: {
    className: 'sc-tag--mythic_void',
    renderIcon: (size) => <MythicVoidIcon size={size} />,
  },
};

export function useUserTag(userId: string | null | undefined): UserTagView | null {
  const id = userId ? normalizeTagUserId(userId) : '';
  const tag = useSlice('ui.user_tags', (v) => (id ? (v?.tags[id] ?? null) : null));

  useEffect(() => {
    if (!id) return;
    return watchUserTag(id);
  }, [id]);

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
  const special =
    style && Object.hasOwn(SPECIAL_TAG_STYLES, style) ? SPECIAL_TAG_STYLES[style] : undefined;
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
  const [c1, c2] = resolveTagGradientColors(gradient);
  return (
    <span
      className={compact ? 'sc-tag is-compact' : 'sc-tag'}
      data-ui="user-tag"
      style={{ '--tag-c1': c1, '--tag-c2': c2 } as CSSProperties}
    >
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
  const directLabel = directTag?.custom_label?.trim() ? directTag : null;
  const fetched = useUserTag(directLabel ? null : userId);
  const tag = directLabel ?? fetched;
  const label = tag?.custom_label?.trim();
  if (!tag || !label) return null;

  return (
    <span className="sc-tag-group">
      <CustomTagPill label={label} gradient={tag.gradient} style={tag.style} compact={compact} />
    </span>
  );
});
