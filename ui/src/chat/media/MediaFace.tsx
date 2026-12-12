import { memo, useCallback, useState } from 'react';
import { rpc, usePageVisible, useSlice } from '../../core';
import { useT } from '../../i18n';
import { CloudOffIcon, RotateCcwIcon } from '../../ui';
import { BlurImage } from './BlurImage';
import { MotionImage } from './MotionImage';
import { ImageOffIcon } from './mediaIcons';
import { useCalmMotion } from './mediaUtils';

export const Shimmer = memo(function Shimmer() {
  const calm = useCalmMotion();
  const visible = usePageVisible();
  if (calm || !visible) return null;
  return <span aria-hidden="true" className="ch-media-shimmer" />;
});

export const MediaFace = memo(function MediaFace({
  mediaId,
  variant = 'thumb',
  compact = false,
}: {
  mediaId: string;
  variant?: 'thumb' | 'image';
  compact?: boolean;
}) {
  const t = useT();
  const calm = useCalmMotion();
  const visible = usePageVisible();
  const pic = useSlice(`chat_media:${mediaId}`, (p) => p);
  const state = pic?.state ?? 'idle';
  const rev = pic?.rev ?? 0;
  const gone = state === 'deleted' || state === 'lost' ? state : null;
  const failed = state === 'failed';
  const srcBase =
    variant === 'image'
      ? (pic?.src ?? `/m/chatmedia/${mediaId}/image`)
      : (pic?.thumb ?? `/m/chatmedia/${mediaId}/thumb`);
  const placeholder = pic?.placeholder ?? null;
  const motionSrc = pic?.motion ?? null;
  const imgKey = `${srcBase}:${rev}`;
  const [decodedKey, setDecodedKey] = useState<string | null>(null);
  const [brokenKey, setBrokenKey] = useState<string | null>(null);

  const onLoad = useCallback(() => {
    setDecodedKey(imgKey);
  }, [imgKey]);

  const onError = useCallback(() => {
    setBrokenKey(imgKey);
  }, [imgKey]);

  const retry = useCallback(() => {
    void rpc('chat.media_retry', { id: mediaId }).catch(() => {});
  }, [mediaId]);

  if (gone) {
    const label = gone === 'deleted' ? t('chGalTileDeleted') : t('chGalTileLost');
    return (
      <div data-ui="chat-media-gone" data-state={gone} className="ch-media-gone">
        {gone === 'deleted' ? (
          <ImageOffIcon size={compact ? 16 : 20} />
        ) : (
          <CloudOffIcon size={compact ? 16 : 20} />
        )}
        {!compact && <span className="ch-media-gone__label">{label}</span>}
        {gone === 'lost' && (
          <button
            type="button"
            title={t('chGalTileLostRetry')}
            aria-label={t('chGalTileLostRetry')}
            onClick={(e) => {
              e.stopPropagation();
              retry();
            }}
            className="ch-media-gone__retry"
          >
            <RotateCcwIcon size={12} />
            {!compact && <span>{t('chGalTileRetry')}</span>}
          </button>
        )}
      </div>
    );
  }

  const imgFailed = failed || brokenKey === imgKey;
  const ready = decodedKey === imgKey && !imgFailed;

  return (
    <div className="ch-media-face">
      <BlurImage src={placeholder} covered={ready} holdMs={calm ? 0 : 220} />
      {!ready && !imgFailed && <Shimmer />}
      {visible && !imgFailed && (
        <img
          key={imgKey}
          src={srcBase}
          alt=""
          draggable={false}
          decoding="async"
          loading="lazy"
          onLoad={onLoad}
          onError={onError}
          className={ready ? 'ch-media-face__img is-ready' : 'ch-media-face__img'}
        />
      )}
      {ready && motionSrc && <MotionImage src={motionSrc} cover />}
      {pic?.animated && (
        <span data-ui="chat-media-gif" className="ch-media-gif">
          {t('chGalTileGif')}
        </span>
      )}
      {imgFailed && (
        <button
          type="button"
          title={t('chGalTileFailed')}
          aria-label={t('chGalTileFailed')}
          onClick={(e) => {
            e.stopPropagation();
            retry();
          }}
          className="ch-media-fail-btn"
        >
          <RotateCcwIcon size={compact ? 14 : 16} />
          {!compact && <span>{t('chGalTileRetry')}</span>}
        </button>
      )}
    </div>
  );
});
