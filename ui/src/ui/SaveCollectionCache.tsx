import { memo } from 'react';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useLang, useT } from '../i18n';
import { formatBytes } from './formatBytes';
import { ArrowDownToLineIcon, CheckIcon, LockIcon } from './Icons';
import { ActionTile, ProgressCard } from './SaveCollectionProgress';

export type SaveSliceKey = 'ui.playlist_save' | 'ui.album_save';

type CacheProgressSlice = {
  preparing: boolean;
  done: number;
  total: number;
  failed: number;
};

const sameCacheProgress = (a: CacheProgressSlice, b: CacheProgressSlice) =>
  a.preparing === b.preparing && a.done === b.done && a.total === b.total && a.failed === b.failed;

type CacheIdleSlice = {
  busy: boolean;
  saved: number;
  total: number;
  estimatedBytes: number;
  large: boolean;
};

const sameCacheIdle = (a: CacheIdleSlice, b: CacheIdleSlice) =>
  a.busy === b.busy &&
  a.saved === b.saved &&
  a.total === b.total &&
  a.estimatedBytes === b.estimatedBytes &&
  a.large === b.large;

const CacheProgressLeaf = memo(function CacheProgressLeaf({
  sliceKey,
  onCancel,
}: {
  sliceKey: SaveSliceKey;
  onCancel: () => void;
}) {
  const t = useT();
  const state = useSlice(
    sliceKey,
    (s): CacheProgressSlice => ({
      preparing: s?.cache_preparing ?? true,
      done: s?.cache_done ?? 0,
      total: s?.cache_total ?? 0,
      failed: s?.cache_failed ?? 0,
    }),
    sameCacheProgress,
  );
  return (
    <ProgressCard
      label={state.preparing ? t('saveCachePreparing') : t('saveCacheProgress')}
      done={state.done}
      total={state.total}
      failed={state.failed}
      onCancel={onCancel}
    />
  );
});

const CacheIdleTile = memo(function CacheIdleTile({
  sliceKey,
  onStart,
}: {
  sliceKey: SaveSliceKey;
  onStart: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const state = useSlice(
    sliceKey,
    (s): CacheIdleSlice => ({
      busy: s?.cache_busy ?? false,
      saved: s?.saved ?? 0,
      total: s?.total ?? 0,
      estimatedBytes: s?.estimated_bytes ?? 0,
      large: s?.large_collection ?? false,
    }),
    sameCacheIdle,
  );
  const complete = state.total > 0 && state.saved >= state.total;
  const partial = state.saved > 0 && !complete;
  const tracksText = t('plTracksCount', { count: state.total });
  return (
    <ActionTile
      icon={complete ? <CheckIcon size={15} /> : <ArrowDownToLineIcon size={15} />}
      accent={complete}
      title={
        complete ? t('saveCacheAllSaved') : partial ? t('saveCacheResume') : t('saveCacheTitle')
      }
      subtitle={
        complete
          ? t('saveCacheSavedSub', { tracks: tracksText })
          : t('saveCacheSub', { tracks: tracksText, size: formatBytes(state.estimatedBytes, lang) })
      }
      badge={partial ? `${state.saved}/${state.total}` : undefined}
      hint={
        state.busy ? t('saveBusyHint') : !complete && state.large ? t('saveLargeHint') : undefined
      }
      footnote={
        <>
          <LockIcon size={10} />
          {t('saveCacheProtected')}
        </>
      }
      disabled={state.busy || state.total === 0}
      onClick={onStart}
    />
  );
});

export const CacheSection = memo(function CacheSection({
  sliceKey,
  onStart,
  onCancel,
}: {
  sliceKey: SaveSliceKey;
  onStart: () => void;
  onCancel: () => void;
}) {
  const caching = useSlice(sliceKey, (s) => s?.caching ?? false);
  if (caching) {
    return (
      <ProfileScope id="save-cache-progress">
        <CacheProgressLeaf sliceKey={sliceKey} onCancel={onCancel} />
      </ProfileScope>
    );
  }
  return (
    <ProfileScope id="save-cache-tile">
      <CacheIdleTile sliceKey={sliceKey} onStart={onStart} />
    </ProfileScope>
  );
});
