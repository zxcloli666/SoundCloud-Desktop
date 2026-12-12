import { memo, useEffect, useLayoutEffect, useRef } from 'react';
import { type MessageKey, useT } from '../i18n';
import {
  Button,
  ImagePlusIcon,
  Modal,
  SafeImg,
  Slider,
  TriangleAlertIcon,
  ZoomInIcon,
  ZoomOutIcon,
} from '../ui';
import './CoverEditorModal.css';

export type CoverFrame = { x: number; y: number; side: number };
export type CoverSize = { width: number; height: number };
export type CoverSource = { url: string; image: HTMLImageElement; size: CoverSize };
export type CoverDraft =
  | { kind: 'loading' }
  | { kind: 'problem'; error: MessageKey }
  | { kind: 'ready'; source: CoverSource; frame: CoverFrame };

const COVER_MIN = 300;
const ZOOM_LIMIT = 4;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const maxZoom = (s: CoverSize) => clamp(Math.min(s.width, s.height) / COVER_MIN, 1, ZOOM_LIMIT);
const zoomOf = (f: CoverFrame, s: CoverSize) => Math.min(s.width, s.height) / f.side;

function clampFrame(f: CoverFrame, s: CoverSize): CoverFrame {
  const full = Math.min(s.width, s.height);
  const side = clamp(f.side, full / maxZoom(s), full);
  const half = side / 2;
  return { side, x: clamp(f.x, half, s.width - half), y: clamp(f.y, half, s.height - half) };
}

function zoomFrame(f: CoverFrame, z: number, s: CoverSize): CoverFrame {
  return clampFrame({ ...f, side: Math.min(s.width, s.height) / z }, s);
}

function panFrame(f: CoverFrame, dx: number, dy: number, vp: number, s: CoverSize): CoverFrame {
  if (vp <= 0) return f;
  const scale = f.side / vp;
  return clampFrame({ ...f, x: f.x - dx * scale, y: f.y - dy * scale }, s);
}

function paint(img: HTMLImageElement | null, f: CoverFrame, s: CoverSize, vp: number) {
  if (!img || vp === 0) return;
  const scale = vp / f.side;
  const left = (f.x - f.side / 2) * scale;
  const top = (f.y - f.side / 2) * scale;
  img.style.transform = `translate3d(${-left}px, ${-top}px, 0) scale(${zoomOf(f, s)})`;
}

function CoverStage({
  source,
  frame,
  label,
  onFrame,
  onSubmit,
}: {
  source: CoverSource;
  frame: CoverFrame;
  label: string;
  onFrame: (f: CoverFrame) => void;
  onSubmit: () => void;
}) {
  const stageRef = useRef<HTMLDivElement | null>(null);
  const imgRef = useRef<HTMLImageElement | null>(null);
  const live = useRef(frame);
  const grab = useRef<{ id: number; x: number; y: number } | null>(null);
  const report = useRef(onFrame);
  report.current = onFrame;

  useLayoutEffect(() => {
    live.current = frame;
    paint(imgRef.current, frame, source.size, stageRef.current?.clientWidth ?? 0);
  }, [frame, source.size]);

  useEffect(() => {
    const node = stageRef.current;
    if (!node) return;
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const next = zoomFrame(
        live.current,
        zoomOf(live.current, source.size) * Math.exp(-e.deltaY * 0.0015),
        source.size,
      );
      live.current = next;
      paint(imgRef.current, next, source.size, node.clientWidth);
      report.current(next);
    };
    node.addEventListener('wheel', onWheel, { passive: false });
    return () => node.removeEventListener('wheel', onWheel);
  }, [source.size]);

  const minSide = Math.min(source.size.width, source.size.height);

  return (
    <div
      ref={stageRef}
      data-ui="playlist-cover-crop"
      role="group"
      tabIndex={0}
      aria-label={label}
      className="pl-crop"
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        e.currentTarget.dataset.moving = '';
        grab.current = { id: e.pointerId, x: e.clientX, y: e.clientY };
      }}
      onPointerMove={(e) => {
        const held = grab.current;
        if (!held || held.id !== e.pointerId) return;
        const next = panFrame(
          live.current,
          e.clientX - held.x,
          e.clientY - held.y,
          stageRef.current?.clientWidth ?? 0,
          source.size,
        );
        live.current = next;
        paint(imgRef.current, next, source.size, stageRef.current?.clientWidth ?? 0);
        grab.current = { ...held, x: e.clientX, y: e.clientY };
      }}
      onPointerUp={(e) => {
        if (grab.current?.id !== e.pointerId) return;
        grab.current = null;
        delete e.currentTarget.dataset.moving;
        report.current(live.current);
      }}
      onKeyDown={(e) => {
        if (e.key === 'Enter') {
          e.preventDefault();
          onSubmit();
        }
      }}
    >
      <SafeImg
        ref={imgRef}
        src={source.url}
        alt=""
        draggable={false}
        className="pl-crop__img"
        style={{
          width: `${(source.size.width / minSide) * 100}%`,
          height: `${(source.size.height / minSide) * 100}%`,
        }}
      />
      <div aria-hidden="true" data-scheme="dark" className="pl-crop__grid">
        <span className="pl-crop__v" />
        <span className="pl-crop__h" />
      </div>
    </div>
  );
}

export const CoverEditorModal = memo(function CoverEditorModal({
  open,
  draft,
  onClose,
  onPick,
  onFrame,
  onSave,
}: {
  open: boolean;
  draft: CoverDraft;
  onClose: () => void;
  onPick: () => void;
  onFrame: (f: CoverFrame) => void;
  onSave: () => void;
}) {
  const t = useT();
  const ready = draft.kind === 'ready';
  const topZoom = ready ? maxZoom(draft.source.size) : 1;

  return (
    <Modal
      open={open}
      title={t('plCoverTitle')}
      closeLabel={t('close')}
      onClose={onClose}
      width={380}
      footer={
        <div className="pl-cedit__foot">
          <Button variant="ghost" size="sm" icon={<ImagePlusIcon size={14} />} onClick={onPick}>
            {t('plCoverReplace')}
          </Button>
          <div className="pl-cedit__foot-r">
            <Button variant="ghost" size="sm" onClick={onClose}>
              {t('cancel')}
            </Button>
            <Button variant="primary" size="sm" disabled={!ready} onClick={onSave}>
              {t('plSave')}
            </Button>
          </div>
        </div>
      }
    >
      <div data-ui="playlist-cover-editor" className="pl-cedit">
        {ready ? (
          <>
            <CoverStage
              source={draft.source}
              frame={draft.frame}
              label={t('plCoverCrop')}
              onFrame={onFrame}
              onSubmit={onSave}
            />
            <div className="pl-cedit__zoom">
              <ZoomOutIcon size={15} />
              <Slider
                ariaLabel={t('plCoverZoom')}
                value={zoomOf(draft.frame, draft.source.size)}
                min={1}
                max={topZoom}
                step={0.01}
                onChange={(z) => {
                  if (topZoom > 1) onFrame(zoomFrame(draft.frame, z, draft.source.size));
                }}
              />
              <ZoomInIcon size={15} />
            </div>
          </>
        ) : draft.kind === 'loading' ? (
          <div className="pl-cedit__place">
            <span className="ui-save-spin" aria-hidden="true" />
          </div>
        ) : (
          <div className="pl-cedit__place is-problem">
            <TriangleAlertIcon size={26} />
            <span className="pl-cedit__err">{t(draft.error)}</span>
            <Button variant="primary" size="sm" icon={<ImagePlusIcon size={14} />} onClick={onPick}>
              {t('plCoverPickAnother')}
            </Button>
          </div>
        )}
      </div>
    </Modal>
  );
});
