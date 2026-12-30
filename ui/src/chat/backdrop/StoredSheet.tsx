import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatBackdropStoredItemView } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  ChevronLeftIcon,
  ImageIcon,
  LoaderIcon,
  RotateCcwIcon,
  TriangleAlertIcon,
  UploadIcon,
  VirtualGrid,
} from '../../ui';
import { BlurImage } from '../media/BlurImage';

export const SheetTitle = memo(function SheetTitle({ onBack }: { onBack: () => void }) {
  const t = useT();
  const backRef = useRef<HTMLButtonElement | null>(null);
  useEffect(() => {
    backRef.current?.focus();
  }, []);
  return (
    <div className="ch-bg-sheet-head">
      <button
        ref={backRef}
        type="button"
        data-stored-back=""
        aria-label={t('chStoBack')}
        data-ui="back"
        onClick={onBack}
        className="ch-bg-sheet-back"
      >
        <ChevronLeftIcon size={18} />
      </button>
      <h2 className="ch-bg-picker__title">{t('chBgStored')}</h2>
    </div>
  );
});

const StoredTileCard = memo(function StoredTileCard({
  item,
  onPick,
  onPreview,
}: {
  item: ChatBackdropStoredItemView;
  onPick: (item: ChatBackdropStoredItemView) => void;
  onPreview: (item: ChatBackdropStoredItemView) => void;
}) {
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  return (
    <button
      type="button"
      data-tile=""
      onClick={() => onPick(item)}
      onMouseEnter={() => onPreview(item)}
      onFocus={() => onPreview(item)}
      className="ch-bg-stored-tile"
    >
      {item.placeholder && <BlurImage src={item.placeholder} covered={false} zoom="is-zoom-md" />}
      {brokenSrc !== item.thumb && (
        <img
          src={item.thumb}
          alt=""
          draggable={false}
          decoding="async"
          loading="lazy"
          onError={() => setBrokenSrc(item.thumb)}
          className="ch-bg-stored-tile__img"
        />
      )}
    </button>
  );
});

export const StoredSheet = memo(function StoredSheet({
  onPick,
  onPreview,
  onPhoto,
}: {
  onPick: (item: ChatBackdropStoredItemView) => void;
  onPreview: (item: ChatBackdropStoredItemView) => void;
  onPhoto: () => void;
}) {
  const t = useT();
  const stored = useSlice('ui.chat_backdrop_stored', (s) => s);
  const items = stored?.items ?? [];

  const getKey = useCallback((item: ChatBackdropStoredItemView) => item.id, []);
  const renderItem = useCallback(
    (item: ChatBackdropStoredItemView) => (
      <StoredTileCard item={item} onPick={onPick} onPreview={onPreview} />
    ),
    [onPick, onPreview],
  );
  const onNearEnd = useCallback(() => {
    if (stored?.more && !stored.more_loading && !stored.loading && !stored.more_error) {
      void rpc('ui.chat_backdrop_stored_more').catch(() => {});
    }
  }, [stored?.more, stored?.more_loading, stored?.loading, stored?.more_error]);

  const reload = () => void rpc('ui.chat_backdrop_stored_open').catch(() => {});

  return (
    <div data-ui="chat-backdrop-stored-sheet" className="ch-bg-stored">
      {stored?.failed ? (
        <div className="ch-bg-stored__state">
          <span className="ch-bg-bad">
            <TriangleAlertIcon size={20} />
          </span>
          <p className="ch-bg-stored__title">{t('chBgErrorsGeneric')}</p>
          <button type="button" onClick={reload} className="ch-bg-stored__btn">
            <RotateCcwIcon size={12} />
            <span>{t('chBgRetry')}</span>
          </button>
        </div>
      ) : !stored?.loaded ? (
        <div className="ch-bg-stored__skel">
          {Array.from({ length: 6 }, (_, i) => (
            <span key={i} className="ch-bg-stored__skel-box" />
          ))}
        </div>
      ) : items.length === 0 && !stored.more ? (
        <div data-ui="chat-backdrop-stored-empty" className="ch-bg-stored__state">
          <span className="ch-bg-stored__ico">
            <ImageIcon size={22} />
          </span>
          <p className="ch-bg-stored__title">{t('chBgStoredEmpty')}</p>
          <p className="ch-bg-stored__line">{t('chBgStoredEmptyLine')}</p>
          <button type="button" onClick={onPhoto} className="ch-bg-stored__btn">
            <UploadIcon size={12} />
            <span>{t('chBgPhoto')}</span>
          </button>
        </div>
      ) : (
        <div data-ui="chat-backdrop-stored-grid" className="ch-bg-stored__grid">
          <VirtualGrid
            items={items}
            minColumnWidth={104}
            rowHeight={(w) => w}
            gap={8}
            overscan={2}
            height={280}
            getKey={getKey}
            renderItem={renderItem}
            onNearEnd={onNearEnd}
          />
          {stored.more_loading && (
            <div className="ch-bg-stored__foot">
              <LoaderIcon size={15} className="ch-bg-spin" />
            </div>
          )}
          {stored.more_error && !stored.more_loading && (
            <div className="ch-bg-stored__foot">
              <button
                type="button"
                onClick={() => void rpc('ui.chat_backdrop_stored_more').catch(() => {})}
                className="ch-bg-stored__btn"
              >
                <RotateCcwIcon size={12} />
                <span>{t('chBgRetry')}</span>
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
});
