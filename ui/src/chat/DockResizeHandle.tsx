import { type KeyboardEvent, memo, type PointerEvent, useRef } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { clampDockWidth, DOCK_DEFAULT, DOCK_MAX, DOCK_MIN } from './openChat';

const KEY_STEP = 16;

type Drag = { startX: number; startWidth: number; width: number };

export const DockResizeHandle = memo(function DockResizeHandle() {
  const t = useT();
  const width = useSlice('ui.chat_dock', (d) => d?.dock_width ?? DOCK_DEFAULT);
  const guideRef = useRef<HTMLDivElement>(null);
  const labelRef = useRef<HTMLSpanElement>(null);
  const drag = useRef<Drag | null>(null);

  const showGuide = (offset: number, value: number) => {
    const guide = guideRef.current;
    if (guide) {
      guide.style.opacity = '1';
      guide.style.transform = `translate3d(${offset}px,0,0)`;
    }
    if (labelRef.current) labelRef.current.textContent = String(value);
  };

  const hideGuide = () => {
    const guide = guideRef.current;
    if (!guide) return;
    guide.style.opacity = '0';
    guide.style.transform = 'translate3d(0,0,0)';
  };

  const setWidth = (next: number) => {
    void rpc('chat.dock_width', { width: clampDockWidth(next) }).catch(() => {});
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    drag.current = { startX: event.clientX, startWidth: width, width };
    showGuide(0, width);
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const state = drag.current;
    if (!state) return;
    state.width = clampDockWidth(state.startWidth + state.startX - event.clientX);
    showGuide(state.startWidth - state.width, state.width);
  };

  const onPointerUp = () => {
    const state = drag.current;
    drag.current = null;
    hideGuide();
    if (state && state.width !== state.startWidth) setWidth(state.width);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'ArrowLeft') setWidth(width + KEY_STEP);
    else if (event.key === 'ArrowRight') setWidth(width - KEY_STEP);
    else return;
    event.preventDefault();
  };

  return (
    <>
      <div
        role="separator"
        aria-orientation="vertical"
        aria-label={t('chDockResize')}
        aria-valuemin={DOCK_MIN}
        aria-valuemax={DOCK_MAX}
        aria-valuenow={width}
        tabIndex={0}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerUp}
        onDoubleClick={() => setWidth(DOCK_DEFAULT)}
        onKeyDown={onKeyDown}
        className="ch-resize"
      >
        <span className="ch-resize__line" />
      </div>
      <div ref={guideRef} aria-hidden="true" className="ch-resize__guide">
        <span ref={labelRef} data-scheme="dark" className="ch-resize__label" />
      </div>
    </>
  );
});
