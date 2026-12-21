import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerClock } from '../core/gen/rpc';
import * as store from '../core/store';
import { useT } from '../i18n';
import { extrapolatePosition, formatTime, SmilePlusIcon } from '../ui';

export const MomentReactionButton = memo(function MomentReactionButton() {
  const t = useT();
  const isCurrent = useSlice('ui.track_play', (p) => p?.is_current ?? false);
  const mobileButtons = useSlice('ui.track_waveform', (w) => w?.mobile_buttons ?? false);
  const values = useSlice('ui.track_waveform', (w) => w?.reaction_values ?? []);
  const [open, setOpen] = useState(false);
  const [second, setSecond] = useState(0);
  const wrapRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!isCurrent && open) setOpen(false);
  }, [isCurrent, open]);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setOpen(false);
    };
    document.addEventListener('mousedown', onDown);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('mousedown', onDown);
      document.removeEventListener('keydown', onKey);
    };
  }, [open]);

  if (!mobileButtons || values.length === 0) return null;

  const toggle = () => {
    if (!open) {
      const clock = store.get('player.clock') as PlayerClock | undefined;
      setSecond(Math.max(0, Math.floor(extrapolatePosition(clock, 0))));
    }
    setOpen((v) => !v);
  };

  return (
    <div ref={wrapRef} className="tr-moment-wrap">
      <button
        type="button"
        disabled={!isCurrent}
        title={t('trReactMoment')}
        aria-label={t('trReactMoment')}
        aria-expanded={open}
        onClick={toggle}
        className={open ? 'tr-rail-btn is-active' : 'tr-rail-btn'}
      >
        <SmilePlusIcon size={15} />
      </button>
      {open && (
        <div data-ui="moment-reaction" className="tr-moment-pop">
          <span className="tr-moment-pop__time">{formatTime(second)}</span>
          {values.map((item) => (
            <button
              key={item.value_urn}
              type="button"
              className="tr-moment-pop__emoji"
              onClick={() => {
                void rpc('ui.track_react_moment', { second, value_urn: item.value_urn }).catch(
                  () => {},
                );
                setOpen(false);
              }}
            >
              {item.emoji}
            </button>
          ))}
        </div>
      )}
    </div>
  );
});
