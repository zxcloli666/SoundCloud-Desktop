import { isPageVisible, listenStream, startVisibleRaf } from '../../core';
import type { DeckSceneMotion } from '../../core/gen/rpc';
import { type AmbientMatter, type SceneReaction, stillReaction } from './ambientMatter';

export type SceneClock = { phase: number };

export type ScrollPauseHandle = {
  readonly paused: boolean;
  subscribe: (fn: () => void) => () => void;
};

export function createScrollPause(): ScrollPauseHandle & { setPaused: (next: boolean) => void } {
  let paused = false;
  const listeners = new Set<() => void>();
  return {
    get paused() {
      return paused;
    },
    subscribe(fn) {
      listeners.add(fn);
      return () => {
        listeners.delete(fn);
      };
    },
    setPaused(next) {
      if (paused === next) return;
      paused = next;
      for (const fn of listeners) fn();
    },
  };
}

export function startSceneLoop(
  renderer: () => AmbientMatter | null,
  clock: SceneClock,
  motion: () => DeckSceneMotion,
  scrollPause?: ScrollPauseHandle,
): () => void {
  let live = true;
  let last = 0;
  let blend = 0;
  let lastBass = 0;
  let contourKick = 0;
  let contourExposure = 0;
  let lastAccent = Number.NEGATIVE_INFINITY;
  let available = false;
  let target: [number, number, number, number] = [0, 0, 0, 0];
  const lead: [number, number, number, number] = [0, 0, 0, 0];
  const values: [number, number, number, number] = [0, 0, 0, 0];
  const reaction: SceneReaction = { ...stillReaction };

  let stopStream: (() => void) | null = null;
  let stopRaf: (() => void) | null = null;

  const follow = (elapsed: number, m: DeckSceneMotion) => {
    for (let i = 0; i < 4; i += 1) {
      const next = target[i] ?? 0;
      const curLead = lead[i] ?? 0;
      const curVal = values[i] ?? 0;
      const speed = next > curLead ? m.speeds_up[i]! : m.speeds_down[i]!;
      const factor = Math.exp(-elapsed / speed);
      const difference = curLead - next;
      lead[i] = next + difference * factor;
      values[i] = next + (curVal - next + (difference * elapsed) / speed) * factor;
    }
    reaction.energy = values[0];
    reaction.bass = values[1];
    reaction.pulse = values[2];
    reaction.flux = values[3];
    reaction.available = available;
  };

  const onSpectrum = (buf: ArrayBuffer) => {
    if (!live || buf.byteLength < 4) return;
    const view = new DataView(buf);
    const len = Math.floor(buf.byteLength / 4);
    if (len === 0) return;
    const m = motion();
    available = true;
    const bassBins = Math.max(1, Math.min(m.bass_bins, len));
    let bass = 0;
    let energy = 0;
    for (let i = 0; i < len; i += 1) {
      const v = view.getFloat32(i * 4, true) || 0;
      energy += v;
      if (i < bassBins) bass += v;
    }
    bass = Math.min(1, (bass * m.bass_gain) / bassBins);
    const pulse = Math.min(1, Math.max(0, bass - lastBass) * m.pulse_gain);
    const now = performance.now();
    if (
      bass >= m.accent_bass_min &&
      pulse >= m.accent_pulse_min &&
      now - lastAccent >= m.accent_gap_ms
    ) {
      contourKick = Math.min(1, contourKick + m.accent_kick_base + pulse * m.accent_kick_pulse);
      lastAccent = now;
    }
    lastBass = bass;
    target = [Math.min(1, (energy * m.energy_gain) / len), bass, pulse, pulse];
  };

  const pauseLoop = () => {
    if (stopRaf) {
      stopRaf();
      stopRaf = null;
    }
    if (stopStream) {
      stopStream();
      stopStream = null;
    }
    last = 0;
  };

  const startLoop = () => {
    if (!live || stopRaf) return;
    stopStream = listenStream('player.spectrum', onSpectrum);
    stopRaf = startVisibleRaf(
      (now) => {
        const m = motion();
        const elapsed = last ? now - last : m.frame_ms + 3;
        if (elapsed < m.frame_ms) return;
        last = now;
        const dt = Math.min(elapsed, m.max_step_ms);
        blend += (1 - blend) * (1 - Math.exp(-dt / m.blend_ms));
        clock.phase += (dt / 1000) * (m.phase_base + blend * m.phase_blend);
        follow(dt, m);
        const attack = Math.exp(-dt / m.contour_attack_ms);
        const decay = Math.exp(-dt / m.contour_decay_ms);
        const span = Math.max(1, m.contour_decay_ms - m.contour_attack_ms);
        contourExposure =
          contourExposure * attack + (contourKick * (decay - attack) * m.contour_decay_ms) / span;
        contourKick *= decay;
        renderer()?.draw(clock.phase, reaction, blend, 1 + contourExposure);
      },
      {
        onHide: () => {
          last = 0;
        },
      },
    );
  };

  const syncPause = () => {
    if (!live || scrollPause?.paused) {
      pauseLoop();
    } else {
      startLoop();
    }
  };

  syncPause();
  const stopPauseSub = scrollPause?.subscribe(syncPause) ?? null;

  return () => {
    live = false;
    stopPauseSub?.();
    pauseLoop();
    if (isPageVisible()) {
      renderer()?.draw(clock.phase, stillReaction, 0);
    }
  };
}
