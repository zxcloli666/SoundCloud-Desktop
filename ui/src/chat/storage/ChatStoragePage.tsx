import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { goBack, navigate, useCanGoBack } from '../../router';
import { ArrowLeftIcon } from '../../ui';
import { CacheCard } from './CacheCard';
import { ChatUsageList } from './ChatUsageList';
import { DeleteAllCard, DeleteAllDialog } from './DeleteAllCard';
import { DeleteConfirmDialog } from './DeleteConfirm';
import { GridToolbar } from './GridToolbar';
import { MediaGrid } from './MediaGrid';
import { StorageHero } from './StorageHero';
import { StorageStarPreview } from './StorageStarPreview';
import { StorageLoadingSkeleton, StoragePageError } from './StorageStates';
import './chat-storage.css';
import './chat-storage-cards.css';
import './chat-storage-extra.css';
import './chat-storage-overlays.css';

export const ChatStoragePage = memo(function ChatStoragePage() {
  const t = useT();
  const canBack = useCanGoBack();
  const mode = useSlice('ui.chat_storage_summary', (s) => s?.mode ?? 'loading');

  useEffect(() => {
    void rpc('ui.chat_storage_mount').catch(() => {});
    return () => {
      void rpc('ui.chat_storage_unmount').catch(() => {});
    };
  }, []);

  const onBack = () => {
    if (canBack) goBack();
    else navigate('/chats');
  };

  return (
    <ProfileScope id="chat-storage-page">
      <section data-ui="chat-storage" className="ch-sto">
        <header className="ch-sto__head">
          <button
            type="button"
            title={t('chStoBack')}
            aria-label={t('chStoBack')}
            onClick={onBack}
            className="ch-sto__back"
          >
            <ArrowLeftIcon size={16} />
          </button>
          <h1 className="ch-sto__title">{t('chStoTitle')}</h1>
        </header>

        {mode === 'loading' ? (
          <StorageLoadingSkeleton />
        ) : mode === 'error' ? (
          <StoragePageError />
        ) : mode === 'locked' ? (
          <div className="ch-sto__stack">
            <StorageStarPreview />
            <CacheCard />
          </div>
        ) : (
          <div className="ch-sto__stack">
            <StorageHero />
            <ChatUsageList />
            <div className="ch-sto__grid-sec">
              <GridToolbar />
              <MediaGrid />
            </div>
            <CacheCard />
            <DeleteAllCard />
          </div>
        )}

        <DeleteConfirmDialog />
        <DeleteAllDialog />
      </section>
    </ProfileScope>
  );
});
