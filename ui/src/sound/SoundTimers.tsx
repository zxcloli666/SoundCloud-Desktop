import { memo, useState } from 'react';
import { rpc, useSlice, useVisibleInterval } from '../core';
import { useT } from '../i18n';
import { Chip, CloseIcon, formatTime, IconButton, ListEndIcon, LoopAbIcon, MoonIcon } from '../ui';
import { sameList } from './same';

const EMPTY: number[] = [];
const TICK_MS = 5000;
const MINUTE_MS = 60_000;

const SleepRunning = memo(function SleepRunning({ endsAt }: { endsAt: number | null }) {
  const t = useT();
  const [now, setNow] = useState(() => Date.now());
  useVisibleInterval(endsAt !== null, () => setNow(Date.now()), TICK_MS);
  const minutes = endsAt === null ? 0 : Math.max(1, Math.ceil((endsAt - now) / MINUTE_MS));
  return (
    <button
      type="button"
      title={t('sndSleepCancel')}
      aria-label={t('sndSleepCancel')}
      className="sound-running"
      onClick={() => void rpc('sleep.cancel').catch(() => {})}
    >
      {endsAt === null ? t('sndSleepEnd') : t('sndSleepMinutes', { count: minutes })}
      <CloseIcon size={10} />
    </button>
  );
});

export const SleepControl = memo(function SleepControl() {
  const t = useT();
  const kind = useSlice('player.sleep', (s) => s?.kind ?? null);
  const endsAt = useSlice('player.sleep', (s) => s?.ends_at ?? null);
  const minutes = useSlice('ui.sound', (s) => s?.sleep_minutes ?? EMPTY, sameList);

  return (
    <div data-ui="sound-sleep" className="sound-knob">
      <div className="sound-knob__head">
        <span className="sound-knob__icon" aria-hidden="true">
          <MoonIcon size={13} />
        </span>
        <span className="sound-label">{t('sndSleep')}</span>
        {kind && <SleepRunning endsAt={kind === 'time' ? endsAt : null} />}
      </div>
      <div className="sound-knob__row">
        {minutes.map((count) => (
          <Chip
            key={count}
            className="snd-chip snd-chip--num"
            title={t('sndSleepMinutes', { count })}
            aria-label={t('sndSleepMinutes', { count })}
            label={count}
            onClick={() => void rpc('sleep.start', { minutes: count }).catch(() => {})}
          />
        ))}
        <Chip
          className="snd-chip snd-chip--num"
          active={kind === 'track'}
          aria-pressed={kind === 'track'}
          title={t('sndSleepEnd')}
          aria-label={t('sndSleepEnd')}
          label={<ListEndIcon size={13} />}
          onClick={() => void rpc('sleep.at_track_end').catch(() => {})}
        />
      </div>
    </div>
  );
});

export const LoopControl = memo(function LoopControl() {
  const t = useT();
  const playing = useSlice('player.now', (s) => Boolean(s?.track));
  const a = useSlice('player.now', (s) => s?.ab_loop?.a ?? null);
  const b = useSlice('player.now', (s) => s?.ab_loop?.b ?? null);
  const mark = (bound: 'a' | 'b') => void rpc('ui.sound_mark_loop', { bound }).catch(() => {});

  return (
    <div data-ui="sound-loop" className="sound-knob">
      <div className="sound-knob__head">
        <span className="sound-knob__icon" aria-hidden="true">
          <LoopAbIcon size={14} />
        </span>
        <span className="sound-label">{t('sndLoop')}</span>
      </div>
      <div className="sound-knob__row">
        <Chip
          className="snd-chip snd-chip--mark"
          disabled={!playing}
          active={a !== null}
          aria-pressed={a !== null}
          title={t('sndLoopA')}
          label="A"
          trailing={a !== null && <span className="snd-chip__time">{formatTime(a)}</span>}
          onClick={() => mark('a')}
        />
        <Chip
          className="snd-chip snd-chip--mark"
          disabled={a === null}
          active={b !== null}
          aria-pressed={b !== null}
          title={t('sndLoopB')}
          label="B"
          trailing={b !== null && <span className="snd-chip__time">{formatTime(b)}</span>}
          onClick={() => mark('b')}
        />
        <IconButton
          variant="ghost"
          size="sm"
          round
          title={t('sndLoopClear')}
          aria-label={t('sndLoopClear')}
          className={a === null ? 'sound-hidden' : undefined}
          icon={<CloseIcon size={12} />}
          onClick={() => void rpc('player.ab_clear').catch(() => {})}
        />
      </div>
    </div>
  );
});
