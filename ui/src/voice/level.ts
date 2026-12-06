import { type RefObject, useEffect } from 'react';
import { onEvent, rpc } from '../core';
import type { VoiceLevel } from '../core/gen/rpc';
import { startVisibleInterval, usePageVisible } from '../core/visibility';

export const SPEECH = 'speech';
const DECAY_MS = 140;

export function shapeLevel(rms: number): number {
  return Math.min(1, Math.sqrt(Math.max(0, rms)) * 1.25);
}

export function onVoiceLevel(handler: (level: VoiceLevel) => void): () => void {
  return onEvent('voice.level', (payload) => {
    const level = payload as VoiceLevel | null;
    if (level && typeof level.rms === 'number') handler(level);
  });
}

export function useLevelDrive(
  ref: RefObject<HTMLElement | null>,
  input: string | null | undefined,
  active: boolean,
): void {
  const visible = usePageVisible();

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    if (!active || !visible) {
      el.style.setProperty('--lvl', '0');
      return;
    }

    let level = 0;
    let lastAt = 0;

    const write = (next: number) => {
      el.style.setProperty('--lvl', next.toFixed(3));
    };

    const off = onVoiceLevel((ev) => {
      if (input ? ev.input !== input : ev.input === SPEECH) return;
      const raw = shapeLevel(ev.rms);
      level = raw > level ? level * 0.35 + raw * 0.65 : level * 0.55 + raw * 0.45;
      lastAt = performance.now();
      write(level);
    });

    const stopDecay = startVisibleInterval(() => {
      if (level > 0 && performance.now() - lastAt >= DECAY_MS) {
        level = 0;
        write(0);
      }
    }, DECAY_MS);

    return () => {
      off();
      stopDecay();
      el.style.setProperty('--lvl', '0');
    };
  }, [ref, input, active, visible]);
}

export function useVoiceMeter(wanted: boolean): void {
  const visible = usePageVisible();

  useEffect(() => {
    if (!wanted || !visible) return;
    void rpc('voice.meter', { on: true }).catch(() => {});
    return () => {
      void rpc('voice.meter', { on: false }).catch(() => {});
    };
  }, [wanted, visible]);
}
