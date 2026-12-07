import { memo } from 'react';
import { useT } from '../../i18n';
import { ImageIcon, LoaderIcon, RotateCcwIcon } from '../../ui';

export const GalleryLoading = memo(function GalleryLoading() {
  const t = useT();
  return (
    <div role="status" aria-label={t('chGalGridLoading')} className="ch-gal__skel">
      {Array.from({ length: 9 }, (_, i) => (
        <span key={i} className="ch-gal__skel-cell" />
      ))}
    </div>
  );
});

export const GalleryEmpty = memo(function GalleryEmpty({
  more,
  loading,
  onMore,
}: {
  more: boolean;
  loading: boolean;
  onMore: () => void;
}) {
  const t = useT();
  return (
    <div data-ui="chat-gallery-empty" className="ch-gal__state">
      <ImageIcon size={24} />
      <p className="ch-gal__state-title">{t('chGalGridEmpty')}</p>
      <span className="ch-gal__state-hint">{t('chGalGridEmptyHint')}</span>
      {more && (
        <button type="button" disabled={loading} onClick={onMore} className="ch-btn ch-btn--ghost">
          {loading ? <LoaderIcon size={13} className="ch-spin" /> : null}
          <span>{t('chGalGridOlder')}</span>
        </button>
      )}
    </div>
  );
});

export const GalleryFailed = memo(function GalleryFailed({ onRetry }: { onRetry: () => void }) {
  const t = useT();
  return (
    <div className="ch-gal__state">
      <p className="ch-gal__state-title">{t('chGalGridFailed')}</p>
      <button type="button" onClick={onRetry} className="ch-btn ch-btn--ghost">
        <RotateCcwIcon size={13} />
        <span>{t('chGalGridRetry')}</span>
      </button>
    </div>
  );
});

export const GalleryFooter = memo(function GalleryFooter({
  more,
  loading,
  stalled,
  error,
  onMore,
}: {
  more: boolean;
  loading: boolean;
  stalled: boolean;
  error: boolean;
  onMore: () => void;
}) {
  const t = useT();
  if (error) {
    return (
      <div className="ch-gal__foot">
        <span>{t('chGalGridMoreFailed')}</span>
        <button type="button" onClick={onMore} className="ch-btn ch-btn--ghost">
          <RotateCcwIcon size={12} />
          <span>{t('chGalGridRetry')}</span>
        </button>
      </div>
    );
  }
  if (loading) {
    return (
      <div className="ch-gal__foot">
        <LoaderIcon size={14} className="ch-spin" />
      </div>
    );
  }
  if (stalled && more) {
    return (
      <div className="ch-gal__foot">
        <button type="button" onClick={onMore} className="ch-btn ch-btn--ghost">
          <span>{t('chGalGridOlder')}</span>
        </button>
      </div>
    );
  }
  return null;
});
