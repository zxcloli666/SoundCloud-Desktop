import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { MomentMarkView, PlayerClock, WaveVoiceDotView } from '../core/gen/rpc';
import * as store from '../core/store';
import { useT } from '../i18n';
import { Avatar, extrapolatePosition, formatCount, formatTime, imageProxyUrl, Seek } from '../ui';
import './TrackWaveform.css';

const MOMENT_BLOOM_MS = 2400;
const VOICE_BLOOM_MS = 4600;

const MomentMarks = memo(function MomentMarks({
  marks,
  durationSec,
  isCurrent,
  onSeek,
}: {
  marks: ReadonlyArray<MomentMarkView>;
  durationSec: number;
  isCurrent: boolean;
  onSeek: (sec: number) => void;
}) {
  const nodesRef = useRef<Map<number, HTMLButtonElement>>(new Map());

  useEffect(() => {
    if (!isCurrent || marks.length === 0 || durationSec <= 0) return;
    let raf = 0;
    let lastPos = -1;
    const timers = new Map<number, number>();
    const tick = () => {
      if (document.visibilityState !== 'hidden') {
        const clock = store.get('player.clock') as PlayerClock | undefined;
        const pos = extrapolatePosition(clock, 0);
        if (clock?.playing && lastPos >= 0) {
          const prevRatio = lastPos / durationSec;
          const nextRatio = pos / durationSec;
          const step = nextRatio - prevRatio;
          if (step > 0 && step < 0.03) {
            for (const m of marks) {
              const r = m.second / durationSec;
              if (r >= prevRatio && r <= nextRatio) {
                const el = nodesRef.current.get(m.slot);
                if (el) {
                  el.dataset.bloom = '1';
                  const prevTimer = timers.get(m.slot);
                  if (prevTimer) window.clearTimeout(prevTimer);
                  timers.set(
                    m.slot,
                    window.setTimeout(() => {
                      delete el.dataset.bloom;
                      timers.delete(m.slot);
                    }, MOMENT_BLOOM_MS),
                  );
                }
              }
            }
          }
        }
        lastPos = pos;
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(raf);
      for (const id of timers.values()) window.clearTimeout(id);
    };
  }, [isCurrent, marks, durationSec]);

  if (marks.length === 0) return null;

  return (
    <div className="tr-marks">
      {marks.map((m) => (
        <button
          key={m.slot}
          ref={(el) => {
            if (el) nodesRef.current.set(m.slot, el);
            else nodesRef.current.delete(m.slot);
          }}
          type="button"
          data-ui="moment-reaction-mark"
          data-own={m.own ? '1' : undefined}
          style={{ left: `${m.pct}%` }}
          className={m.own ? 'tr-mark is-own' : 'tr-mark'}
          onClick={() => onSeek(m.second)}
        >
          <span>{m.emoji}</span>
          <span className="tr-mark__count">{formatCount(m.total)}</span>
          <span className="tr-mark__tip" role="tooltip">
            <span className="tr-mark__tip-time">{formatTime(m.second)}</span>
            {m.breakdown.map((b) => (
              <span key={b.valueUrn} className="tr-mark__tip-item">
                {b.emoji} {formatCount(b.count)}
              </span>
            ))}
          </span>
        </button>
      ))}
    </div>
  );
});

const WaveVoices = memo(function WaveVoices({
  dots,
  durationMs,
  isCurrent,
  onSeek,
}: {
  dots: ReadonlyArray<WaveVoiceDotView>;
  durationMs: number;
  isCurrent: boolean;
  onSeek: (sec: number) => void;
}) {
  const t = useT();
  const nodesRef = useRef<Map<number, HTMLButtonElement>>(new Map());

  useEffect(() => {
    if (!isCurrent || dots.length === 0 || durationMs <= 0) return;
    let raf = 0;
    let lastPos = -1;
    const timers = new Map<number, number>();
    const durSec = durationMs / 1000;
    const tick = () => {
      if (document.visibilityState !== 'hidden') {
        const clock = store.get('player.clock') as PlayerClock | undefined;
        const pos = extrapolatePosition(clock, 0);
        if (clock?.playing && lastPos >= 0) {
          const prevRatio = lastPos / durSec;
          const nextRatio = pos / durSec;
          const delta = nextRatio - prevRatio;
          if (delta > 0 && delta < 0.03) {
            for (const d of dots) {
              const r = d.timestampMs / durationMs;
              if (r >= prevRatio && r <= nextRatio) {
                const el = nodesRef.current.get(d.slot);
                if (el) {
                  el.dataset.bloom = '1';
                  const prevTimer = timers.get(d.slot);
                  if (prevTimer) window.clearTimeout(prevTimer);
                  timers.set(
                    d.slot,
                    window.setTimeout(() => {
                      delete el.dataset.bloom;
                      timers.delete(d.slot);
                    }, VOICE_BLOOM_MS),
                  );
                }
              }
            }
          }
        }
        lastPos = pos;
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(raf);
      for (const id of timers.values()) window.clearTimeout(id);
    };
  }, [isCurrent, dots, durationMs]);

  if (dots.length === 0) return null;

  return (
    <div className="tr-voices">
      {dots.map((d) => (
        <button
          key={d.slot}
          ref={(el) => {
            if (el) nodesRef.current.set(d.slot, el);
            else nodesRef.current.delete(d.slot);
          }}
          type="button"
          style={{ left: `${d.pct}%` }}
          className="tr-voice-dot"
          aria-label={t('trSeekTo', { time: formatTime(d.timestampMs / 1000) })}
          onClick={() => onSeek(d.timestampMs / 1000)}
        >
          <span className="tr-voice-pip" />
          <span className="tr-voice-pill" role="tooltip">
            <Avatar src={imageProxyUrl(d.avatarUrl, 'small')} alt={d.username} size={20} />
            <span className="tr-voice-pill__body">{d.body}</span>
            {d.count > 1 && (
              <span className="tr-voice-pill__more">
                {t('trVoicesHere', { count: d.count - 1 })}
              </span>
            )}
          </span>
        </button>
      ))}
    </div>
  );
});

export const TrackWaveformSection = memo(function TrackWaveformSection({
  locked,
}: {
  locked: boolean;
}) {
  const t = useT();
  const wave = useSlice('ui.track_waveform', (w) => w);
  const isCurrent = useSlice('ui.track_play', (p) => p?.isCurrent ?? false);
  const isPlaying = useSlice('ui.track_play', (p) => p?.isPlaying ?? false);

  const onSeek = useCallback((seconds: number) => {
    void rpc('ui.track_seek', { seconds }).catch(() => {});
  }, []);

  if (!wave?.urn) return null;
  const durationSec = Math.max(0, wave.durationMs / 1000);

  return (
    <div className="tr-floor">
      <MomentMarks
        marks={wave.momentMarks}
        durationSec={durationSec}
        isCurrent={isCurrent}
        onSeek={onSeek}
      />
      <div className="tr-floor__seek">
        <Seek
          variant="waveform"
          bars={wave.bars}
          liveClock={isCurrent}
          playing={isCurrent ? isPlaying : false}
          durationSec={durationSec}
          loading={wave.loading}
          disabled={locked}
          showTimes
          timesLayout="below"
          dataUi="waveform"
          ariaLabel={t('trPlay')}
          onSeek={onSeek}
          className="tr-seek"
        />
        <WaveVoices
          dots={wave.voiceDots}
          durationMs={wave.durationMs}
          isCurrent={isCurrent}
          onSeek={onSeek}
        />
      </div>
    </div>
  );
});
