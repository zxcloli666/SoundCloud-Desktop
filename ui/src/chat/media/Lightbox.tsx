import { memo, useCallback, useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useBackHandler, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { ChevronLeftIcon, ChevronRightIcon } from '../../ui';
import { LightboxBar } from './LightboxBar';
import { LightboxStage } from './LightboxStage';
import { LightboxStrip } from './LightboxStrip';
import type { ZoomPan } from './useZoomPan';

export const LightboxHost = memo(function LightboxHost({
  onJumpMessage,
}: {
  onJumpMessage?: (convId: string, seq: number) => void;
}) {
  const t = useT();
  const viewer = useSlice('ui.chat_media_overlays', (o) => o?.viewer ?? null);
  const [zoom, setZoom] = useState<ZoomPan | null>(null);

  const close = useCallback(() => {
    void rpc('ui.chat_viewer_close').catch(() => {});
  }, []);

  const step = useCallback((delta: number) => {
    void rpc('ui.chat_viewer_step', { delta }).catch(() => {});
  }, []);

  const select = useCallback((index: number) => {
    void rpc('ui.chat_viewer_select', { index }).catch(() => {});
  }, []);

  const open = Boolean(viewer && viewer.items.length > 0);
  useBackHandler(open, close);
  useEffect(() => {
    if (!open) return;
    if (document.activeElement instanceof HTMLElement) {
      document.activeElement.blur();
    }
  }, [open]);

  useEffect(() => {
    if (!viewer) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'ArrowLeft') {
        e.preventDefault();
        step(-1);
        return;
      }
      if (e.key === 'ArrowRight') {
        e.preventDefault();
        step(1);
        return;
      }
      if (e.key === '+' || e.key === '=') {
        e.preventDefault();
        zoom?.zoomIn();
        return;
      }
      if (e.key === '-') {
        e.preventDefault();
        zoom?.zoomOut();
        return;
      }
      if (e.key === '0') {
        e.preventDefault();
        zoom?.reset();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [viewer, step, zoom]);

  if (!viewer || viewer.items.length === 0) return null;
  const item = viewer.items[viewer.index] ?? viewer.items[0];
  if (!item) return null;

  const hasPrev = viewer.index > 0 || viewer.more;
  const hasNext = viewer.index < viewer.items.length - 1;
  const alt =
    item.count > 1
      ? t('chGalViewAltOf', {
          n: item.position + 1,
          total: item.count,
          name: item.author_name,
        })
      : t('chGalViewAlt', { name: item.author_name });

  const handleJump =
    viewer.can_jump && item.seq !== null
      ? () => {
          const seq = item.seq;
          close();
          if (seq !== null) {
            if (onJumpMessage) {
              onJumpMessage(viewer.conv_id, seq);
            } else {
              void rpc('chat.jump', { conv: viewer.conv_id, seq }).catch(() => {});
            }
          }
        }
      : null;

  return createPortal(
    <ProfileScope id="chat-lightbox">
      <div
        role="dialog"
        aria-modal="true"
        aria-label={t('chGalViewLabel')}
        data-ui="chat-lightbox"
        data-scheme="dark"
        className="ch-lb"
      >
        <LightboxBar
          item={item}
          index={viewer.index}
          total={viewer.items.length}
          canJump={viewer.can_jump}
          zoom={zoom}
          onJump={handleJump}
          onClose={close}
        />

        <div className="ch-lb__main">
          {hasPrev && (
            <button
              type="button"
              title={t('chGalViewPrev')}
              aria-label={t('chGalViewPrev')}
              onClick={() => step(-1)}
              className="ch-lb__nav is-prev"
            >
              <ChevronLeftIcon size={22} />
            </button>
          )}
          <LightboxStage
            key={item.media_id}
            item={item}
            alt={alt}
            remoteZoomed={viewer.zoomed}
            onZoom={setZoom}
            onBackdrop={close}
          />
          {hasNext && (
            <button
              type="button"
              title={t('chGalViewNext')}
              aria-label={t('chGalViewNext')}
              onClick={() => step(1)}
              className="ch-lb__nav is-next"
            >
              <ChevronRightIcon size={22} />
            </button>
          )}
        </div>

        <LightboxStrip
          items={viewer.items}
          index={viewer.index}
          loadingOlder={viewer.loading_older}
          onSelect={select}
        />
      </div>
    </ProfileScope>,
    document.body,
  );
});
