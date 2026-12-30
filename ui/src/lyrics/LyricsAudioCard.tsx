import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerNow } from '../core/gen/rpc';
import * as socket from '../core/socket';
import * as store from '../core/store';
import { useT } from '../i18n';
import { Slider, VolumeIcon } from '../ui';
import './LyricsAudioCard.css';

const VOLUME_SNAPS = [50, 100] as const;
const RATE_MIN = 0.5;
const RATE_MAX = 2.0;
const RATE_STEP = 0.01;
const RATE_SNAPS = [1.0] as const;

function readVolume(): number {
  const now = store.get('player.now') as PlayerNow | undefined;
  return now?.volume ?? 100;
}

function readRate(): number {
  const now = store.get('player.now') as PlayerNow | undefined;
  return now?.rate ?? 1;
}

function subscribeNow(listener: () => void): () => void {
  const stop = store.listen('player.now', listener);
  const release = socket.hold('player.now');
  return () => {
    stop();
    release();
  };
}

function formatRate(rate: number): string {
  return `${rate.toFixed(2)}×`;
}

export const LyricsAudioCard = memo(function LyricsAudioCard({
  widthClass,
}: {
  widthClass: string;
}) {
  const t = useT();
  const volLabelRef = useRef<HTMLSpanElement | null>(null);
  const rateLabelRef = useRef<HTMLButtonElement | null>(null);
  const rate = useSlice('player.now', (n) => n?.rate ?? 1);
  const volume = useSlice('player.now', (n) => n?.volume ?? 100);
  const volumeBoost200 = useSlice('settings.desktop', (s) => s?.volume_boost_200 ?? false);
  const volumeMax = volumeBoost200 ? 200 : 150;
  const isDefaultRate = Math.abs(rate - 1) < 0.005;

  const paintVol = useCallback((v: number) => {
    const text = `${Math.round(v)}%`;
    if (volLabelRef.current && volLabelRef.current.textContent !== text) {
      volLabelRef.current.textContent = text;
    }
  }, []);

  const paintRate = useCallback((r: number) => {
    const text = formatRate(r);
    if (rateLabelRef.current && rateLabelRef.current.textContent !== text) {
      rateLabelRef.current.textContent = text;
    }
  }, []);

  useEffect(() => {
    paintVol(readVolume());
    paintRate(readRate());
    return subscribeNow(() => {
      paintVol(readVolume());
      paintRate(readRate());
    });
  }, [paintRate, paintVol]);

  const onVolumeChange = useCallback(
    (next: number) => {
      paintVol(next);
      void rpc('player.set_volume', { volume: next }).catch(() => {});
    },
    [paintVol],
  );

  const onRateChange = useCallback(
    (next: number) => {
      const snapped = Number((Math.round(next / RATE_STEP) * RATE_STEP).toFixed(2));
      paintRate(snapped);
      void rpc('player.set_rate', { rate: snapped }).catch(() => {});
    },
    [paintRate],
  );

  const tickLeft = `${((1 - RATE_MIN) / (RATE_MAX - RATE_MIN)) * 100}%`;

  return (
    <div className={`ly-audio ${widthClass}`}>
      <div className="ly-audio__vol">
        <button
          type="button"
          className="ly-audio__mute"
          aria-label={t('mute')}
          title={t('mute')}
          onClick={() => void rpc('player.toggle_mute').catch(() => {})}
        >
          <VolumeIcon size={16} level={volume} />
        </button>
        <div className="ly-audio__slider">
          <Slider
            orientation="horizontal"
            readValue={readVolume}
            subscribeValue={subscribeNow}
            min={0}
            max={volumeMax}
            snapPoints={VOLUME_SNAPS}
            warnAbove={100}
            ariaLabel={t('volume')}
            title={t('volumeResetHint')}
            dataUi="volume"
            formatTip={null}
            onChange={onVolumeChange}
            onDoubleClick={() => void rpc('player.reset_volume').catch(() => {})}
          />
        </div>
        <span ref={volLabelRef} className="ly-audio__num">
          {Math.round(volume)}%
        </span>
      </div>

      <div className="ly-audio__rate">
        <div className="ly-audio__rate-head">
          <span className="ly-audio__rate-label">{t('lyPlaybackSpeed')}</span>
          <button
            ref={rateLabelRef}
            type="button"
            className={isDefaultRate ? 'ly-audio__rate-val' : 'ly-audio__rate-val is-custom'}
            title={isDefaultRate ? t('lyPlaybackSpeed') : t('lyPlaybackSpeedReset')}
            onClick={() => {
              if (!isDefaultRate) void rpc('player.reset_rate').catch(() => {});
            }}
          >
            {formatRate(rate)}
          </button>
        </div>
        <Slider
          orientation="horizontal"
          readValue={readRate}
          subscribeValue={subscribeNow}
          min={RATE_MIN}
          max={RATE_MAX}
          step={RATE_STEP}
          snapPoints={RATE_SNAPS}
          snapRadius={0.03}
          ariaLabel={t('lyPlaybackSpeed')}
          title={t('lyPlaybackSpeedReset')}
          dataUi="playback-rate"
          formatTip={null}
          onChange={onRateChange}
          onDoubleClick={() => void rpc('player.reset_rate').catch(() => {})}
        />
        <div className="ly-audio__tick-wrap" aria-hidden="true">
          <span className="ly-audio__tick" style={{ left: tickLeft }} />
        </div>
      </div>
    </div>
  );
});
