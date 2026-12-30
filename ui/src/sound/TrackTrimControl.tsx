import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerClock, PlayerDeck } from '../core/gen/rpc';
import * as store from '../core/store';
import { useT } from '../i18n';
import { Chip, CloseIcon, extrapolatePosition, formatTime, IconButton, SlidersIcon } from '../ui';
import './TrackTrimControl.css';

export const TrackTrimControl = memo(function TrackTrimControl() {
  const t = useT();
  const urn = useSlice('player.now', (n) => n?.track ?? null);
  const durationSec = useSlice('player.deck', (d) => d?.duration ?? 0);
  const trim = useSlice('settings.core', (s) => (urn ? (s?.track_trims?.[urn] ?? null) : null));
  const inRoom = useSlice('rooms.state', (r) => Boolean(r?.code && r.phase !== 'idle'));

  const durationMs = Math.max(0, Math.round(durationSec * 1000));
  const startMs = trim?.start_ms ?? null;
  const endMs = trim?.end_ms ?? null;
  const hasTrim = startMs != null || endMs != null;

  const currentPosMs = useCallback(() => {
    const clock = store.get('player.clock') as PlayerClock | undefined;
    const deck = store.get('player.deck') as PlayerDeck | undefined;
    const dur = deck?.duration ?? durationSec;
    return Math.max(0, Math.round(extrapolatePosition(clock, dur) * 1000));
  }, [durationSec]);

  const applyTrim = useCallback(
    (nextStart: number | null, nextEnd: number | null) => {
      if (!urn) return;
      void rpc('player.set_trim', {
        urn,
        start_ms: nextStart ?? undefined,
        end_ms: nextEnd ?? undefined,
      }).catch(() => {});
    },
    [urn],
  );

  const onMarkStart = useCallback(() => {
    const pos = currentPosMs();
    const clampedEnd = endMs != null && endMs <= pos + 1000 ? null : endMs;
    applyTrim(pos, clampedEnd);
  }, [applyTrim, currentPosMs, endMs]);

  const onMarkEnd = useCallback(() => {
    const pos = currentPosMs();
    if (pos < 1000) return;
    const clampedStart = startMs != null && startMs >= pos - 1000 ? null : startMs;
    applyTrim(clampedStart, pos);
  }, [applyTrim, currentPosMs, startMs]);

  const nudgeStart = useCallback(
    (deltaMs: number) => {
      const base = startMs ?? 0;
      const maxStart = endMs != null ? Math.max(0, endMs - 1000) : Math.max(0, durationMs - 1000);
      const next = Math.max(0, Math.min(maxStart, base + deltaMs));
      applyTrim(next > 0 ? next : null, endMs);
    },
    [applyTrim, durationMs, endMs, startMs],
  );

  const nudgeEnd = useCallback(
    (deltaMs: number) => {
      if (durationMs <= 0) return;
      const base = endMs ?? durationMs;
      const minEnd = (startMs ?? 0) + 1000;
      const next = Math.max(minEnd, Math.min(durationMs, base + deltaMs));
      applyTrim(startMs, next < durationMs ? next : null);
    },
    [applyTrim, durationMs, endMs, startMs],
  );

  const onClear = useCallback(() => {
    if (!urn) return;
    void rpc('player.clear_trim', { urn }).catch(() => {});
  }, [urn]);

  if (!urn) return null;

  return (
    <div data-ui="sound-trim" className="sound-knob snd-trim">
      <div className="sound-knob__head">
        <span className="sound-knob__icon" aria-hidden="true">
          <SlidersIcon size={13} />
        </span>
        <span className="sound-label">{t('sndTrimTitle')}</span>
        {inRoom && hasTrim && <span className="snd-trim__room">{t('sndTrimRoomBypass')}</span>}
      </div>
      <div className="snd-trim__row">
        <div className="snd-trim__group">
          <Chip
            className="snd-chip snd-chip--mark"
            active={startMs != null}
            aria-pressed={startMs != null}
            title={t('sndTrimSetStart')}
            label={t('sndTrimStart')}
            trailing={<span className="snd-chip__time">{formatTime((startMs ?? 0) / 1000)}</span>}
            onClick={onMarkStart}
          />
          {startMs != null && (
            <div className="snd-trim__step">
              <button type="button" className="snd-trim__nudge" onClick={() => nudgeStart(-1000)}>
                -1s
              </button>
              <button type="button" className="snd-trim__nudge" onClick={() => nudgeStart(1000)}>
                +1s
              </button>
            </div>
          )}
        </div>

        <div className="snd-trim__group">
          <Chip
            className="snd-chip snd-chip--mark"
            active={endMs != null}
            aria-pressed={endMs != null}
            title={t('sndTrimSetEnd')}
            label={t('sndTrimEnd')}
            trailing={
              <span className="snd-chip__time">{formatTime((endMs ?? durationMs) / 1000)}</span>
            }
            onClick={onMarkEnd}
          />
          {endMs != null && (
            <div className="snd-trim__step">
              <button type="button" className="snd-trim__nudge" onClick={() => nudgeEnd(-1000)}>
                -1s
              </button>
              <button type="button" className="snd-trim__nudge" onClick={() => nudgeEnd(1000)}>
                +1s
              </button>
            </div>
          )}
        </div>

        <IconButton
          variant="ghost"
          size="sm"
          round
          title={t('sndTrimReset')}
          aria-label={t('sndTrimReset')}
          className={!hasTrim ? 'sound-hidden' : undefined}
          icon={<CloseIcon size={12} />}
          onClick={onClear}
        />
      </div>
    </div>
  );
});
