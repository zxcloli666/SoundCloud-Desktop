import { rpc, useSlice } from '../core';
import type {
  Language,
  SyncActionBucket,
  SyncActionKind,
  SyncPhase,
  SyncView,
} from '../core/gen/rpc';
import { type MessageKey, selectPluralKey, useLang, useT } from '../i18n';

const HOUR_THRESHOLD_SEC = 90 * 60;
const EMPTY_ACTIONS: readonly SyncActionBucket[] = [];

type Translator = (key: MessageKey, vars?: Record<string, string | number>) => string;

export type SyncAction = {
  label: string;
  run: () => void;
  disabled: boolean;
};

export type SyncItemTone = 'delayed' | 'syncing' | 'failed' | 'dead';

export type SyncBreakdownItem = {
  kind: SyncActionKind;
  count: number;
  label: string;
  meta: string;
  tone: SyncItemTone;
};

export type SyncCopy = {
  state: SyncPhase;
  label: string;
  hint: string;
  connectedNote?: string;
  items: SyncBreakdownItem[];
  action?: SyncAction;
};

export type SyncChipSnap = {
  hasStatus: boolean;
  phase: SyncPhase;
  cooling: boolean;
  pendingCount: number;
  failedOnly: number;
  delayedCount: number;
  deadCount: number;
  retryInSec: number | null;
  actions: readonly SyncActionBucket[];
};

const KIND_NOUN: Record<SyncActionKind, MessageKey> = {
  likes: 'syncKindLikes',
  follows: 'syncKindFollows',
  playlists: 'syncKindPlaylists',
  tracks: 'syncKindTracks',
  comments: 'syncKindComments',
  reactions: 'syncKindReactions',
  other: 'syncKindOther',
};

const KIND_PLURAL: Record<SyncActionKind, readonly [MessageKey, MessageKey, MessageKey]> = {
  likes: ['syncActLikesOne', 'syncActLikesFew', 'syncActLikesMany'],
  follows: ['syncActFollowsOne', 'syncActFollowsFew', 'syncActFollowsMany'],
  playlists: ['syncActPlaylistsOne', 'syncActPlaylistsFew', 'syncActPlaylistsMany'],
  tracks: ['syncActTracksOne', 'syncActTracksFew', 'syncActTracksMany'],
  comments: ['syncActCommentsOne', 'syncActCommentsFew', 'syncActCommentsMany'],
  reactions: ['syncActReactionsOne', 'syncActReactionsFew', 'syncActReactionsMany'],
  other: ['syncActOtherOne', 'syncActOtherFew', 'syncActOtherMany'],
};

export function syncTimeText(t: Translator, sec: number | null | undefined): string {
  if (sec == null || sec < 60) return t('syncRetrySoon');
  if (sec < HOUR_THRESHOLD_SEC) return t('syncRetryMinutes', { count: Math.ceil(sec / 60) });
  return t('syncRetryHours', { count: Math.round(sec / 3600) });
}

export function formatActionCount(
  t: Translator,
  lang: Language,
  kind: SyncActionKind,
  count: number,
): string {
  const [one, few, many] = KIND_PLURAL[kind] ?? KIND_PLURAL.other;
  const key = selectPluralKey(lang, count, one, few, many);
  return t(key, { count });
}

function kindNoun(t: Translator, kind: SyncActionKind): string {
  return t(KIND_NOUN[kind] ?? KIND_NOUN.other);
}

function sameActions(a: readonly SyncActionBucket[], b: readonly SyncActionBucket[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    const x = a[i];
    const y = b[i];
    if (
      !x ||
      !y ||
      x.kind !== y.kind ||
      x.pending_count !== y.pending_count ||
      x.delayed_count !== y.delayed_count ||
      x.failed_count !== y.failed_count ||
      x.dead_count !== y.dead_count ||
      (x.retry_in_sec ?? null) !== (y.retry_in_sec ?? null)
    ) {
      return false;
    }
  }
  return true;
}

export function sameSyncSnap(a: SyncChipSnap, b: SyncChipSnap): boolean {
  return (
    a.hasStatus === b.hasStatus &&
    a.phase === b.phase &&
    a.cooling === b.cooling &&
    a.pendingCount === b.pendingCount &&
    a.failedOnly === b.failedOnly &&
    a.delayedCount === b.delayedCount &&
    a.deadCount === b.deadCount &&
    a.retryInSec === b.retryInSec &&
    sameActions(a.actions, b.actions)
  );
}

export function selectSyncSnap(view: SyncView | undefined): SyncChipSnap {
  const s = view?.status;
  if (!view || !s) {
    return {
      hasStatus: false,
      phase: view?.phase ?? 'synced',
      cooling: view?.cooling ?? false,
      pendingCount: 0,
      failedOnly: 0,
      delayedCount: 0,
      deadCount: 0,
      retryInSec: null,
      actions: EMPTY_ACTIONS,
    };
  }
  return {
    hasStatus: true,
    phase: view.phase,
    cooling: view.cooling,
    pendingCount: s.pending_count,
    failedOnly: view.failed_only,
    delayedCount: s.delayed_count,
    deadCount: s.dead_count,
    retryInSec: s.retry_in_sec ?? null,
    actions: s.actions?.length ? s.actions : EMPTY_ACTIONS,
  };
}

export function useSyncSnap(): SyncChipSnap {
  return useSlice('library.sync', selectSyncSnap, sameSyncSnap);
}

function buildBreakdown(snap: SyncChipSnap, lang: Language, t: Translator): SyncBreakdownItem[] {
  const items: SyncBreakdownItem[] = [];
  for (const bucket of snap.actions) {
    if (bucket.delayed_count > 0) {
      items.push({
        kind: bucket.kind,
        count: bucket.delayed_count,
        label: formatActionCount(t, lang, bucket.kind, bucket.delayed_count),
        meta: syncTimeText(t, bucket.retry_in_sec ?? snap.retryInSec),
        tone: 'delayed',
      });
    }
    if (bucket.dead_count > 0) {
      items.push({
        kind: bucket.kind,
        count: bucket.dead_count,
        label: formatActionCount(t, lang, bucket.kind, bucket.dead_count),
        meta: t('syncStateDead'),
        tone: 'dead',
      });
    }
    if (bucket.failed_count > 0) {
      items.push({
        kind: bucket.kind,
        count: bucket.failed_count,
        label: formatActionCount(t, lang, bucket.kind, bucket.failed_count),
        meta: t('syncStateRetrying'),
        tone: 'failed',
      });
    }
    const queued = Math.max(0, bucket.pending_count - bucket.delayed_count);
    if (queued > 0) {
      items.push({
        kind: bucket.kind,
        count: queued,
        label: formatActionCount(t, lang, bucket.kind, queued),
        meta: t('syncStateQueued'),
        tone: 'syncing',
      });
    }
  }
  return items;
}

export function buildSyncCopy(snap: SyncChipSnap, lang: Language, t: Translator): SyncCopy {
  const time = syncTimeText(t, snap.retryInSec);
  const items = buildBreakdown(snap, lang, t);

  switch (snap.phase) {
    case 'relogin':
      return {
        state: snap.phase,
        label: t('syncChipRelogin'),
        hint: t('syncHintRelogin'),
        items,
        action: {
          label: t('syncSignIn'),
          run: () => void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {}),
          disabled: false,
        },
      };
    case 'dead': {
      const deadItems = items.filter((item) => item.tone === 'dead');
      const only = deadItems.length === 1 ? deadItems[0] : null;
      return {
        state: snap.phase,
        label: only
          ? t('syncChipDeadItem', { item: only.label })
          : t('syncChipDead', { count: snap.deadCount }),
        hint: only ? t('syncHintDeadKind', { what: kindNoun(t, only.kind) }) : t('syncHintDead'),
        items,
        action: {
          label: t('retry'),
          run: () => void rpc('library.sync_retry', {}).catch(() => {}),
          disabled: snap.cooling,
        },
      };
    }
    case 'delayed': {
      const delayedItems = items.filter((item) => item.tone === 'delayed');
      const only = delayedItems.length === 1 ? delayedItems[0] : null;
      return {
        state: snap.phase,
        label: only
          ? t('syncChipDelayedItem', { item: only.label, time: only.meta })
          : t('syncChipDelayed', { count: snap.delayedCount, time }),
        hint: only
          ? t('syncHintDelayedKind', { what: kindNoun(t, only.kind), time: only.meta })
          : delayedItems.length > 1
            ? t('syncHintDelayedMulti')
            : t('syncHintDelayed', { count: snap.delayedCount, time }),
        connectedNote: t('syncAccountOk'),
        items,
      };
    }
    case 'failed': {
      const failedItems = items.filter((item) => item.tone === 'failed');
      const only = failedItems.length === 1 ? failedItems[0] : null;
      return {
        state: snap.phase,
        label: only
          ? t('syncChipFailedItem', { item: only.label })
          : t('syncChipFailed', { count: snap.failedOnly }),
        hint: only
          ? t('syncHintFailedKind', { what: kindNoun(t, only.kind) })
          : t('syncHintFailed'),
        items,
      };
    }
    case 'syncing': {
      const queuedItems = items.filter((item) => item.tone === 'syncing');
      const only = queuedItems.length === 1 ? queuedItems[0] : null;
      return {
        state: snap.phase,
        label: only
          ? t('syncChipSyncingItem', { item: only.label })
          : t('syncChipSyncing', { count: snap.pendingCount }),
        hint: t('syncHintSyncing'),
        connectedNote: t('syncAccountOk'),
        items,
      };
    }
    default:
      return {
        state: snap.phase,
        label: t('syncChipSynced'),
        hint: t('syncHintSynced'),
        items: [],
      };
  }
}

export function useSyncCopy(snap: SyncChipSnap): SyncCopy {
  const t = useT();
  const lang = useLang();
  return buildSyncCopy(snap, lang, t);
}
