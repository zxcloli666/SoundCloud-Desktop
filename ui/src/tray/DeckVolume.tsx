import {
  type KeyboardEvent,
  memo,
  type PointerEvent,
  useRef,
  useState,
  type WheelEvent,
} from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { VolumeIcon } from '../ui';
import './DeckVolume.css';

const SEGMENTS = 10;

type VolumeState = {
  volume: number;
  muted: boolean;
};

function sameVolume(a: VolumeState, b: VolumeState): boolean {
  return a.volume === b.volume && a.muted === b.muted;
}

function snapVolume(raw: number, bypassSnap: boolean): number {
  const clamped = Math.max(0, Math.min(100, Math.round(raw)));
  if (bypassSnap) return clamped;
  if (Math.abs(clamped - 50) <= 3) return 50;
  if (clamped >= 97) return 100;
  return clamped;
}

export const DeckVolume = memo(function DeckVolume() {
  const t = useT();
  const state = useSlice(
    'player.now',
    (now): VolumeState => {
      const vol = now?.volume ?? 100;
      return {
        volume: vol,
        muted: vol === 0,
      };
    },
    sameVolume,
  );

  const meterRef = useRef<HTMLDivElement | null>(null);
  const draggingRef = useRef(false);
  const [hover, setHover] = useState(false);

  const applyFromX = (clientX: number, bypassSnap: boolean) => {
    const el = meterRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    if (rect.width <= 0) return;
    const ratio = (clientX - rect.left) / rect.width;
    const next = snapVolume(ratio * 100, bypassSnap);
    void rpc('player.set_volume', { volume: next }).catch(() => {});
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    draggingRef.current = true;
    applyFromX(event.clientX, event.shiftKey);
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    applyFromX(event.clientX, event.shiftKey);
  };

  const onPointerUp = (event: PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    draggingRef.current = false;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  };

  const onWheel = (event: WheelEvent<HTMLDivElement>) => {
    event.preventDefault();
    const step = event.shiftKey ? 1 : 5;
    const dir = event.deltaY < 0 || event.deltaX > 0 ? 1 : -1;
    const next = Math.max(0, Math.min(100, state.volume + dir * step));
    void rpc('player.set_volume', { volume: next }).catch(() => {});
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (
      event.key !== 'ArrowUp' &&
      event.key !== 'ArrowDown' &&
      event.key !== 'ArrowLeft' &&
      event.key !== 'ArrowRight'
    ) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    const step = event.shiftKey ? 1 : 5;
    const dir = event.key === 'ArrowUp' || event.key === 'ArrowRight' ? 1 : -1;
    const next = Math.max(0, Math.min(100, state.volume + dir * step));
    void rpc('player.set_volume', { volume: next }).catch(() => {});
  };

  const litCount = Math.min(SEGMENTS, Math.ceil((Math.min(100, state.volume) / 100) * SEGMENTS));
  const bayClasses = ['dk-vol', hover && 'is-hover', state.muted && 'is-muted']
    .filter(Boolean)
    .join(' ');
  const display = state.volume < 10 ? `0${state.volume}` : String(state.volume);

  return (
    <div
      className={bayClasses}
      data-ui="tray-volume"
      onMouseEnter={() => setHover(true)}
      onMouseLeave={() => setHover(false)}
      onWheel={onWheel}
    >
      <button
        type="button"
        className={state.muted ? 'dk-vol-mute is-muted' : 'dk-vol-mute'}
        aria-label={state.muted ? t('unmute') : t('mute')}
        onClick={() => void rpc('player.toggle_mute').catch(() => {})}
      >
        <VolumeIcon size={13} level={state.volume} />
      </button>

      <div
        ref={meterRef}
        className="dk-vol-meter"
        role="slider"
        tabIndex={0}
        aria-label={t('volume')}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={state.volume}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerUp}
        onDoubleClick={() => void rpc('player.reset_volume').catch(() => {})}
        onKeyDown={onKeyDown}
      >
        {Array.from({ length: SEGMENTS }, (_, index) => {
          const on = index < litCount;
          const mid = index === 4 || index === 9;
          const cls = ['dk-vol-seg', mid && 'is-mid', on && 'is-on'].filter(Boolean).join(' ');
          return <span key={index} className={cls} />;
        })}
      </div>

      <span className="dk-vol-num">{display}</span>
    </div>
  );
});
