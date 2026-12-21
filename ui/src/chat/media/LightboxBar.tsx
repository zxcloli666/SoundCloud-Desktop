import { memo } from 'react';
import type { ChatViewerItem } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { CloseIcon, CornerDownRightIcon, MaximizeIcon, ZoomInIcon, ZoomOutIcon } from '../../ui';
import { useZoomScale, ZOOM_MAX, type ZoomPan } from './useZoomPan';

function formatViewerDate(at: number, lang: string): string {
  if (!at) return '';
  return new Intl.DateTimeFormat(lang, {
    day: 'numeric',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
  }).format(at);
}

export const LightboxBar = memo(function LightboxBar({
  item,
  index,
  total,
  canJump,
  zoom,
  onJump,
  onClose,
}: {
  item: ChatViewerItem;
  index: number;
  total: number;
  canJump: boolean;
  zoom: ZoomPan | null;
  onJump: (() => void) | null;
  onClose: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const scale = useZoomScale(zoom);
  const pct = Math.round(scale * 100);
  const dateText = formatViewerDate(item.at, lang);

  return (
    <div className="ch-lb__bar">
      <div className="ch-lb__who">
        {item.author_name && <span className="ch-lb__author">{item.author_name}</span>}
        {dateText && <span className="ch-lb__date">{dateText}</span>}
        {total > 1 && (
          <span className="ch-lb__counter">{t('chGalViewCounter', { n: index + 1, total })}</span>
        )}
      </div>
      <div className="ch-lb__tools">
        {zoom && (
          <>
            <button
              type="button"
              title={t('chGalViewZoomOut')}
              aria-label={t('chGalViewZoomOut')}
              disabled={scale <= 1}
              onClick={() => zoom.zoomOut()}
              className="ch-lb__btn"
            >
              <ZoomOutIcon size={15} />
            </button>
            <button
              type="button"
              title={t('chGalViewZoomReset')}
              aria-label={t('chGalViewZoomReset')}
              disabled={scale <= 1}
              onClick={() => zoom.reset()}
              className="ch-lb__zoom-pct"
            >
              {scale > 1.01 ? `${pct}%` : <MaximizeIcon size={13} />}
            </button>
            <button
              type="button"
              title={t('chGalViewZoomIn')}
              aria-label={t('chGalViewZoomIn')}
              disabled={scale >= ZOOM_MAX}
              onClick={() => zoom.zoomIn()}
              className="ch-lb__btn"
            >
              <ZoomInIcon size={15} />
            </button>
          </>
        )}
        {canJump && onJump && item.seq !== null && (
          <button
            type="button"
            title={t('chGalViewJump')}
            aria-label={t('chGalViewJump')}
            onClick={onJump}
            className="ch-lb__btn"
          >
            <CornerDownRightIcon size={15} />
          </button>
        )}
        <button
          type="button"
          title={t('chGalViewClose')}
          aria-label={t('chGalViewClose')}
          onClick={onClose}
          className="ch-lb__btn"
        >
          <CloseIcon size={15} />
        </button>
      </div>
    </div>
  );
});
