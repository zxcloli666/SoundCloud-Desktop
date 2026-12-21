import { memo, useCallback, useEffect } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatStored } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { LoaderIcon, RotateCcwIcon, VirtualGrid } from '../../ui';
import { MediaTile } from './MediaTile';
import { StorageEmpty, StorageGridSkeleton, StorageItemsError } from './StorageStates';
import { shallowEq } from './storageUtils';

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return tag === 'INPUT' || tag === 'TEXTAREA' || target.isContentEditable;
}

export const MediaGrid = memo(function MediaGrid() {
  const t = useT();
  const flags = useSlice(
    'ui.chat_storage_summary',
    (s) => ({
      selecting: s?.selecting ?? false,
      hasUndo: s?.undo !== null && s?.undo !== undefined,
      moreLoading: s?.more_loading ?? false,
      moreError: s?.more_error ?? false,
      itemsError: s?.items_error !== null && s?.items_error !== undefined,
      cooldownLeftS: s?.items_cooldown_left_s ?? 0,
    }),
    shallowEq,
  );
  const { selecting, hasUndo, moreLoading, moreError, itemsError, cooldownLeftS } = flags;
  const data = useSlice('ui.chat_storage_items', (v) => v);
  const items = data?.items ?? [];
  const more = data?.more ?? false;
  const loading = data?.loading ?? false;
  const loaded = data?.loaded ?? false;
  const filtered = data?.filtered ?? false;

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (isTypingTarget(e.target)) return;
      const mod = e.metaKey || e.ctrlKey;
      if (mod && !e.shiftKey && !e.altKey && e.key.toLowerCase() === 'a') {
        if (items.length > 0) {
          e.preventDefault();
          void rpc('ui.chat_storage_pick_all').catch(() => {});
        }
        return;
      }
      if (mod && !e.shiftKey && !e.altKey && e.key.toLowerCase() === 'z') {
        if (hasUndo) {
          e.preventDefault();
          void rpc('ui.chat_storage_undo_restore').catch(() => {});
        }
        return;
      }
      if ((e.key === 'Delete' || e.key === 'Backspace') && !mod && !e.altKey && selecting) {
        e.preventDefault();
        void rpc('ui.chat_storage_delete_open', { ids: [] }).catch(() => {});
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [items.length, selecting, hasUndo]);

  const getKey = useCallback((item: ChatStored) => item.id, []);
  const renderItem = useCallback((item: ChatStored) => <MediaTile item={item} />, []);

  const onNearEnd = useCallback(() => {
    if (more && !moreLoading && !loading && !moreError) {
      void rpc('ui.chat_storage_more').catch(() => {});
    }
  }, [more, moreLoading, loading, moreError]);

  if (!loaded && loading && items.length === 0) {
    return <StorageGridSkeleton />;
  }

  if (itemsError && items.length === 0) {
    return <StorageItemsError cooldownLeftS={cooldownLeftS} />;
  }

  if (loaded && items.length === 0) {
    return <StorageEmpty filtered={filtered} />;
  }

  return (
    <ProfileScope id="chat-storage-grid">
      <div data-ui="chat-storage-grid" className="ch-sto-grid-wrap">
        <VirtualGrid
          items={items}
          minColumnWidth={132}
          rowHeight={(w) => w}
          gap={8}
          overscan={3}
          useMainScroll
          getKey={getKey}
          renderItem={renderItem}
          onNearEnd={onNearEnd}
          className="ch-sto-vgrid"
        />
        {moreLoading && (
          <div className="ch-sto-grid__foot">
            <LoaderIcon size={16} className="ch-spin" />
          </div>
        )}
        {moreError && !moreLoading && (
          <div className="ch-sto-grid__foot">
            <span>{t('chStoErrMore')}</span>
            <button
              type="button"
              disabled={cooldownLeftS > 0}
              onClick={() => void rpc('ui.chat_storage_more').catch(() => {})}
              className="ch-sto-bar__btn"
            >
              <RotateCcwIcon size={12} />
              <span>{t('chStoRetry')}</span>
            </button>
          </div>
        )}
      </div>
    </ProfileScope>
  );
});
