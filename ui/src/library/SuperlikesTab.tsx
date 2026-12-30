import { memo, useCallback } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { LibraryTrackItem, OrderTarget, SuperlikeQuota } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Link } from '../router';
import {
  Empty,
  PlayIcon,
  ShuffleIcon,
  Skeleton,
  SuperHeart,
  useListReorder,
  VirtualList,
} from '../ui';
import { SyncNoticeCard } from './LibraryNotices';
import { LibraryTrackRow } from './LibraryTrackRow';
import { TrackColumnsHeader } from './LikesTab';
import './SuperlikesTab.css';

const EMPTY_TRACKS: LibraryTrackItem[] = [];

export const SuperlikesHero = memo(function SuperlikesHero({
  quota,
  canPlay,
}: {
  quota: SuperlikeQuota | null;
  canPlay: boolean;
}) {
  const t = useT();
  const caps = useCapabilities();

  const onPlayAll = useCallback(() => {
    void rpc('ui.library_play_all', { source: 'superlikes', shuffle: false }).catch(() => {});
  }, []);

  const onShuffle = useCallback(() => {
    void rpc('ui.library_play_all', { source: 'superlikes', shuffle: true }).catch(() => {});
  }, []);

  return (
    <section className="lib-super-hero">
      <div className="lib-super-hero__heart" aria-hidden="true">
        <SuperHeart size={56} />
      </div>
      <div className="lib-super-hero__copy">
        <p className="lib-super-hero__kicker">{t('libSuperKicker')}</p>
        <p className="lib-super-hero__tag">{t('libSuperTagline')}</p>
        {quota && (
          <div className="lib-super-hero__quota">
            {quota.limit == null ? (
              <span className="lib-super-hero__count">
                {t('libSuperCount', { count: quota.used })}
              </span>
            ) : (
              <>
                <span className="lib-super-hero__pill">
                  {t('libSuperUsedOf', { used: quota.used, limit: quota.limit })}
                </span>
                {caps.payments && (
                  <Link to="/star" className="lib-super-hero__star">
                    <span>{t('libSuperUnlimited')}</span>
                    <strong>{t('star')}</strong>
                  </Link>
                )}
              </>
            )}
          </div>
        )}
      </div>
      {canPlay && (
        <div className="lib-super-hero__acts">
          <button type="button" onClick={onPlayAll} className="lib-super-hero__play">
            <PlayIcon size={14} />
            <span>{t('libSuperPlayAll')}</span>
          </button>
          <button
            type="button"
            onClick={onShuffle}
            title={t('libSuperShuffle')}
            aria-label={t('libSuperShuffle')}
            className="lib-super-hero__shuffle"
          >
            <ShuffleIcon size={15} />
          </button>
        </div>
      )}
    </section>
  );
});

export const SuperlikesTab = memo(function SuperlikesTab() {
  const t = useT();
  const tracks = useSlice('ui.library_collection', (c) => c?.tracks ?? EMPTY_TRACKS);
  const loading = useSlice('ui.library_collection', (c) => c?.loading ?? false);
  const more = useSlice('ui.library_collection', (c) => c?.more ?? false);
  const filter = useSlice('ui.library_collection', (c) => c?.filter ?? '');
  const orderable = useSlice('ui.library_collection', (c) => c?.orderable ?? false);
  const selectionKey = useSlice('ui.library_collection', (c) => c?.selection_key ?? null);
  const quota = useSlice('ui.library_collection', (c) => c?.superlike_quota ?? null);
  const notice = useSlice('ui.library_collection', (c) => c?.notice ?? null);

  const onNearEnd = useCallback(() => {
    if (!more) return;
    void rpc('ui.library_more', { section: 'superlikes' }).catch(() => {});
  }, [more]);

  const onRetry = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'collection' }).catch(() => {});
  }, []);

  const onReorder = useCallback(
    (from: number, to: number) => {
      const moved = tracks[from];
      if (!moved || from === to) return;
      let target: OrderTarget;
      if (to <= 0) {
        target = { to: 'top' };
      } else {
        const anchor = to > from ? tracks[to] : tracks[to - 1];
        if (!anchor) return;
        target = { to: 'after', urn: anchor.urn };
      }
      void rpc('ui.library_reorder', {
        section: 'superlikes',
        urn: moved.urn,
        target,
      }).catch(() => {});
    },
    [tracks],
  );

  const reorder = useListReorder({
    enabled: orderable,
    itemCount: tracks.length,
    rowHeight: 62,
    gap: 2,
    onReorder,
  });

  const getKey = useCallback((item: LibraryTrackItem) => item.urn, []);

  const renderRow = useCallback(
    (item: LibraryTrackItem, index: number) => (
      <LibraryTrackRow
        item={item}
        index={index}
        source="superlikes"
        selectionKey={selectionKey}
        orderSection="superlikes"
        orderable={orderable}
        dragging={reorder.draggingIndex === index}
        fixedSuperliked
        onPointerDownRow={orderable ? reorder.onRowPointerDown : undefined}
      />
    ),
    [orderable, reorder.draggingIndex, reorder.onRowPointerDown, selectionKey],
  );

  return (
    <div className="lib-list-wrap">
      <SuperlikesHero quota={quota} canPlay={tracks.length > 0} />
      {loading && tracks.length === 0 ? (
        <div className="lib-list-skel">
          {Array.from({ length: 6 }, (_, i) => (
            <Skeleton key={i} height={58} radius={14} />
          ))}
        </div>
      ) : tracks.length === 0 ? (
        filter.trim() ? (
          <Empty compact title={more ? t('libSyncSyncing') : t('libNoMatches')} />
        ) : notice ? (
          <SyncNoticeCard notice={notice} onRetry={onRetry} />
        ) : (
          <Empty
            compact
            icon={<SuperHeart size={28} />}
            title={t('libSuperEmptyTitle')}
            hint={t('libSuperEmptyBody')}
          />
        )
      ) : (
        <>
          <TrackColumnsHeader />
          <VirtualList
            items={tracks}
            rowHeight={62}
            gap={2}
            overscan={8}
            initialCount={16}
            useMainScroll
            innerRef={reorder.innerRef}
            overlay={
              <div ref={reorder.lineRef} className="ui-vlist__drop-line" aria-hidden="true" />
            }
            getKey={getKey}
            renderRow={renderRow}
            onNearEnd={more ? onNearEnd : undefined}
            className="lib-vlist"
          />
        </>
      )}
    </div>
  );
});
