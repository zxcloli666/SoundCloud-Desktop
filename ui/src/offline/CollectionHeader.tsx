import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { ChevronLeftIcon, TrashIcon, useFormatBytes } from '../ui';
import { CollectionCover } from './CollectionGrid';

const CONFIRM_MS = 4000;

export const CollectionHeader = memo(function CollectionHeader() {
  const t = useT();
  const formatBytes = useFormatBytes();
  const view = useSlice('ui.offline_collections', (c) => c?.open_view ?? null);
  const [confirming, setConfirming] = useState(false);

  useEffect(() => {
    if (!confirming) return;
    const id = window.setTimeout(() => setConfirming(false), CONFIRM_MS);
    return () => window.clearTimeout(id);
  }, [confirming]);

  if (!view) return null;

  const meta = [
    view.author,
    t('offCollectionSaved', { saved: view.saved_count, total: view.total }),
    formatBytes(view.bytes),
  ]
    .filter(Boolean)
    .join(' · ');

  return (
    <div className="off-chead">
      <button
        type="button"
        onClick={() => void rpc('ui.offline_open_collection', { scope: undefined }).catch(() => {})}
        aria-label={t('back')}
        data-ui="back"
        className="off-chead__back"
      >
        <ChevronLeftIcon size={18} />
      </button>
      <CollectionCover
        kind={view.kind}
        artworkUrl={view.artwork_url}
        className="off-chead__cover"
      />
      <div className="off-chead__info">
        <div className="off-chead__kind">
          {view.kind === 'album' ? t('offKindAlbum') : t('offKindPlaylist')}
        </div>
        <div className="off-chead__title">{view.title}</div>
        <div className="off-chead__sub">{meta}</div>
      </div>
      <button
        type="button"
        onClick={() => {
          if (!confirming) {
            setConfirming(true);
            return;
          }
          setConfirming(false);
          void rpc('ui.offline_remove_collection', { scope: view.scope }).catch(() => {});
        }}
        className={confirming ? 'off-chead__rm is-confirm' : 'off-chead__rm'}
      >
        <TrashIcon size={13} />
        <span>{confirming ? t('offCollectionRemoveConfirm') : t('offCollectionRemove')}</span>
      </button>
    </div>
  );
});
