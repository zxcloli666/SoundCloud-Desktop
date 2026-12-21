import {
  memo,
  type RefObject,
  type SyntheticEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { isPageVisible, rpc, useSlice } from '../../core';
import type { ChatViewerItem } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloudOffIcon, LoaderIcon, RotateCcwIcon } from '../../ui';
import { BlurImage } from './BlurImage';
import { MotionImage } from './MotionImage';
import { ImageOffIcon } from './mediaIcons';
import { useCalmMotion } from './mediaUtils';
import { fitInside, type Size, useZoomPan, type ZoomPan } from './useZoomPan';

const PAD_X = 72;
const PAD_Y = 24;
const FULL_DWELL_MS = 160;
const LOADING_SHOWN_MS = 350;

function useLate(on: boolean, delay: number): boolean {
  const [late, setLate] = useState(false);
  useEffect(() => {
    setLate(false);
    if (!on) return;
    const timer = window.setTimeout(() => setLate(true), delay);
    return () => window.clearTimeout(timer);
  }, [on, delay]);
  return on && late;
}

function useStageSize(ref: RefObject<HTMLElement | null>): Size {
  const [size, setSize] = useState<Size>({ w: 0, h: 0 });
  useLayoutEffect(() => {
    const node = ref.current;
    if (!node) return;
    const update = () => {
      if (!isPageVisible()) return;
      setSize({ w: node.clientWidth, h: node.clientHeight });
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(node);
    return () => observer.disconnect();
  }, [ref]);
  return size;
}

function GoneCard({ state, onRetry }: { state: 'deleted' | 'lost'; onRetry: () => void }) {
  const t = useT();
  return (
    <div data-ui="chat-lightbox-gone" data-state={state} className="ch-lb__gone">
      <span className="ch-lb__gone-ico">
        {state === 'deleted' ? <ImageOffIcon size={26} /> : <CloudOffIcon size={26} />}
      </span>
      <span className="ch-lb__gone-title">
        {state === 'deleted' ? t('chGalTileDeleted') : t('chGalTileLost')}
      </span>
      {state === 'lost' && (
        <button type="button" onClick={onRetry} className="ch-lb__pill-btn">
          <RotateCcwIcon size={13} />
          <span>{t('chGalViewRetry')}</span>
        </button>
      )}
    </div>
  );
}

function FullStatus({
  ready,
  failed,
  onRetry,
}: {
  ready: boolean;
  failed: boolean;
  onRetry: () => void;
}) {
  const t = useT();
  const slow = useLate(!ready && !failed, LOADING_SHOWN_MS);
  if (ready) return null;
  if (failed) {
    return (
      <div className="ch-lb__status">
        <span>{t('chGalViewFailed')}</span>
        <button type="button" onClick={onRetry} className="ch-lb__pill-btn">
          <RotateCcwIcon size={12} />
          <span>{t('chGalViewRetry')}</span>
        </button>
      </div>
    );
  }
  if (!slow) return null;
  return (
    <div role="status" aria-label={t('chGalViewLoading')} className="ch-lb__status">
      <LoaderIcon size={13} className="ch-spin" />
      <span>{t('chGalViewLoading')}</span>
    </div>
  );
}

export const LightboxStage = memo(function LightboxStage({
  item,
  alt,
  remoteZoomed,
  onZoom,
  onBackdrop,
}: {
  item: ChatViewerItem;
  alt: string;
  remoteZoomed: boolean;
  onZoom: (zoom: ZoomPan) => void;
  onBackdrop: () => void;
}) {
  const calm = useCalmMotion();
  const pic = useSlice(`chat_media:${item.media_id}`, (p) => p);
  const state = pic?.state ?? 'idle';
  const fullState = pic?.full_state ?? 'idle';
  const rev = pic?.rev ?? 0;
  const gone = state === 'deleted' || state === 'lost' ? state : null;
  const stageRef = useRef<HTMLDivElement>(null);
  const targetRef = useRef<HTMLDivElement>(null);
  const stage = useStageSize(stageRef);
  const [natural, setNatural] = useState<Size | null>(null);
  const known = item.width > 0 && item.height > 0 ? { w: item.width, h: item.height } : natural;
  const fit = fitInside(
    known ?? { w: 0, h: 0 },
    Math.max(1, stage.w - PAD_X * 2),
    Math.max(1, stage.h - PAD_Y * 2),
  );
  const onZoomedChange = useCallback((zoomed: boolean) => {
    void rpc('ui.chat_viewer_zoom', { zoomed }).catch(() => {});
  }, []);
  const zoom = useZoomPan(stageRef, targetRef, fit, stage, calm, gone === null, onZoomedChange);
  const [thumbShown, setThumbShown] = useState(false);
  const [thumbBrokenSrc, setThumbBrokenSrc] = useState<string | null>(null);
  const fullKey = `${item.media_id}:${rev}`;
  const [decodedKey, setDecodedKey] = useState<string | null>(null);
  const [fullBrokenKey, setFullBrokenKey] = useState<string | null>(null);
  const [wanted, setWanted] = useState(false);

  useEffect(() => {
    onZoom(zoom);
  }, [onZoom, zoom]);

  useEffect(() => {
    if (!remoteZoomed && zoom.scale() > 1.01) {
      zoom.reset();
    }
  }, [remoteZoomed, zoom]);

  useEffect(() => {
    if (!item.media_id) return;
    setNatural(null);
    setThumbShown(false);
    setWanted(false);
    const timer = window.setTimeout(() => setWanted(true), FULL_DWELL_MS);
    return () => window.clearTimeout(timer);
  }, [item.media_id]);

  const learn = (event: SyntheticEvent<HTMLImageElement>, isFull: boolean) => {
    const { naturalWidth, naturalHeight } = event.currentTarget;
    if (naturalWidth <= 0 || naturalHeight <= 0) return;
    setNatural((prev) => (isFull || !prev ? { w: naturalWidth, h: naturalHeight } : prev));
  };

  const retry = useCallback(() => {
    void rpc('chat.media_retry', { id: item.media_id }).catch(() => {});
  }, [item.media_id]);

  const failed = fullState === 'failed' || fullBrokenKey === fullKey;
  const ready = decodedKey === fullKey && !failed;
  const thumbBroken = thumbBrokenSrc === item.thumb;

  return (
    <div
      ref={stageRef}
      data-ui="chat-lightbox-stage"
      className="ch-lb__stage"
      onClick={(event) => {
        if (event.target === event.currentTarget && zoom.scale() <= 1) onBackdrop();
      }}
    >
      {gone ? (
        <GoneCard state={gone} onRetry={retry} />
      ) : (
        <>
          <div className="ch-lb__box" style={{ width: fit.w, height: fit.h }}>
            <div ref={targetRef} role="img" aria-label={alt} className="ch-lb__frame">
              <BlurImage src={item.placeholder} covered={thumbShown || ready} zoom="is-zoom-md" />
              {!thumbBroken && (
                <img
                  src={item.thumb}
                  alt=""
                  aria-hidden="true"
                  draggable={false}
                  onLoad={(event) => {
                    learn(event, false);
                    setThumbShown(true);
                  }}
                  onError={() => setThumbBrokenSrc(item.thumb)}
                  className="ch-lb__img"
                  style={{ visibility: ready ? 'hidden' : undefined }}
                />
              )}
              {wanted && !failed && (
                <img
                  key={fullKey}
                  src={item.src}
                  alt=""
                  aria-hidden="true"
                  draggable={false}
                  decoding="async"
                  onLoad={(event) => {
                    learn(event, true);
                    setDecodedKey(fullKey);
                  }}
                  onError={() => setFullBrokenKey(fullKey)}
                  className={ready ? 'ch-lb__img is-full is-ready' : 'ch-lb__img is-full'}
                />
              )}
              {wanted && item.motion && item.motion_src && (
                <MotionImage src={item.motion_src} cover={false} />
              )}
            </div>
          </div>
          <FullStatus ready={ready} failed={failed} onRetry={retry} />
        </>
      )}
    </div>
  );
});
