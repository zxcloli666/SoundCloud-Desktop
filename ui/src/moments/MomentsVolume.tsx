import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerNow } from '../core/gen/rpc';
import * as socket from '../core/socket';
import * as store from '../core/store';
import { useT } from '../i18n';
import { Slider } from '../ui';
import './MomentsVolume.css';

const VOLUME_SNAPS = [50, 100] as const;

function readVolume(): number {
  const now = store.get('player.now') as PlayerNow | undefined;
  return now?.volume ?? 100;
}

function subscribeVolume(listener: () => void): () => void {
  const stop = store.listen('player.now', listener);
  const release = socket.hold('player.now');
  return () => {
    stop();
    release();
  };
}

function VolumeIcon() {
  return (
    <svg
      width="14"
      height="14"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className="mo-vol__svg"
    >
      <path d="M2.5 6.3h2.4l3-2.5v8.4l-3-2.5H2.5V6.3Z" fill="currentColor" stroke="none" />
      <path className="mo-vol__x" d="M10.4 6.2 13.6 9.8M13.6 6.2 10.4 9.8" />
      <path className="mo-vol__w1" d="M10.4 6.1a2.6 2.6 0 0 1 0 3.8" />
      <path className="mo-vol__w2" d="M12.2 4.3a5.1 5.1 0 0 1 0 7.4" />
    </svg>
  );
}

export const MomentsVolume = memo(function MomentsVolume() {
  const t = useT();
  const volumeBoost200 = useSlice('settings.desktop', (s) => s?.volume_boost_200 ?? false);
  const volumeMax = volumeBoost200 ? 200 : 150;
  const rootRef = useRef<HTMLDivElement | null>(null);
  const pillRef = useRef<HTMLButtonElement | null>(null);
  const pillNumRef = useRef<HTMLSpanElement | null>(null);
  const popNumRef = useRef<HTMLSpanElement | null>(null);

  const paintChrome = useCallback((vol: number) => {
    const level = vol <= 0 ? '0' : vol < 50 ? 'low' : 'high';
    const warn = vol > 100;
    if (rootRef.current) {
      rootRef.current.dataset.vol = level;
      rootRef.current.toggleAttribute('data-warn', warn);
    }
    const text = `${Math.round(vol)}%`;
    if (pillNumRef.current && pillNumRef.current.textContent !== text) {
      pillNumRef.current.textContent = text;
    }
    if (popNumRef.current && popNumRef.current.textContent !== text) {
      popNumRef.current.textContent = text;
    }
  }, []);

  useEffect(() => {
    paintChrome(readVolume());
    return subscribeVolume(() => paintChrome(readVolume()));
  }, [paintChrome]);

  const onVolumeChange = useCallback(
    (next: number) => {
      paintChrome(next);
      void rpc('player.set_volume', { volume: next }).catch(() => {});
    },
    [paintChrome],
  );

  const onReset = useCallback(() => {
    paintChrome(100);
    void rpc('player.reset_volume').catch(() => {});
  }, [paintChrome]);

  const initialVol = readVolume();
  const initialLevel = initialVol <= 0 ? '0' : initialVol < 50 ? 'low' : 'high';
  const initial = `${Math.round(initialVol)}%`;

  return (
    <div
      ref={rootRef}
      data-ui="moments-volume"
      className="mo-vol"
      data-vol={initialLevel}
      data-warn={initialVol > 100 ? '' : undefined}
    >
      <button
        ref={pillRef}
        type="button"
        className="mo-vol__pill"
        aria-label={t('volume')}
        title={t('mute')}
        onClick={() => void rpc('player.toggle_mute').catch(() => {})}
      >
        <VolumeIcon />
        <span ref={pillNumRef} className="mo-vol__pct">
          {initial}
        </span>
      </button>

      <div className="mo-vol__pop" data-no-drag="">
        <div className="mo-vol__card">
          <Slider
            orientation="horizontal"
            wheelTarget={pillRef}
            readValue={readVolume}
            subscribeValue={subscribeVolume}
            min={0}
            max={volumeMax}
            snapPoints={VOLUME_SNAPS}
            warnAbove={100}
            ariaLabel={t('volume')}
            title={t('volumeResetHint')}
            dataUi="moments-volume-slider"
            className="mo-vol__slider"
            formatTip={null}
            onChange={onVolumeChange}
            onDoubleClick={onReset}
          />
          <span ref={popNumRef} className="mo-vol__readout">
            {initial}
          </span>
        </div>
      </div>
    </div>
  );
});
