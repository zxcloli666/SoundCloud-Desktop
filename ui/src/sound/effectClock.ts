import { isPageVisible, listenStream, startVisibleRaf } from '../core';
import type { EffectFrame } from './effectScene';

type Painter = (frame: EffectFrame) => void;

const FRAME_MS = 33;
const BASS_BINS = 8;
const COLOR_EVERY = 60;
const STALE_MS = 350;

const painters = new Set<Painter>();
const bins = new Float32Array(64);
let binCount = 0;
let lastPacket = 0;

const frame: EffectFrame = {
  t: 0,
  level: 0,
  bass: 0,
  accent: '255,85,0',
  ink: '255,255,255',
  bins,
  size: 0,
};

let stopRaf: (() => void) | null = null;
let stopStream: (() => void) | null = null;
let last = 0;
let ticks = 0;

function channels(name: string, fallback: string): string {
  const raw = getComputedStyle(document.documentElement).getPropertyValue(name);
  const parts = raw.match(/\d+/g);
  return parts && parts.length >= 3 ? parts.slice(0, 3).join(',') : fallback;
}

function readColors() {
  frame.accent = channels('--accent-rgb', frame.accent);
  frame.ink = channels('--ink', frame.ink);
}

function mean(from: number, to: number): number {
  const end = Math.min(to, binCount);
  if (end <= from) return 0;
  let sum = 0;
  for (let i = from; i < end; i += 1) sum += bins[i] ?? 0;
  return sum / (end - from);
}

function onSpectrum(buf: ArrayBuffer) {
  if (!isPageVisible() || buf.byteLength < 4) return;
  const view = new DataView(buf);
  const count = Math.min(bins.length, Math.floor(buf.byteLength / 4));
  for (let i = 0; i < count; i += 1) {
    bins[i] = view.getFloat32(i * 4, true) || 0;
  }
  binCount = count;
  lastPacket = performance.now();
}

function attachStream() {
  if (!stopStream && isPageVisible()) {
    stopStream = listenStream('player.spectrum', onSpectrum);
  }
}

function detachStream() {
  if (stopStream) {
    stopStream();
    stopStream = null;
  }
  binCount = 0;
}

function start() {
  last = performance.now();
  readColors();
  attachStream();
  stopRaf = startVisibleRaf(
    (now) => {
      if (now - last < FRAME_MS) return;
      const dt = Math.min(0.1, Math.max(0, (now - last) / 1000));
      last = now;
      if (ticks % COLOR_EVERY === 0) readColors();
      ticks += 1;
      frame.t += dt;
      if (now - lastPacket > STALE_MS) binCount = 0;
      frame.size = binCount;
      frame.level += (mean(0, binCount) * 2.2 - frame.level) * 0.35;
      frame.bass += (mean(0, BASS_BINS) * 2.2 - frame.bass) * 0.35;
      for (const paint of painters) paint(frame);
    },
    {
      onHide: () => {
        detachStream();
        last = 0;
      },
      onShow: () => {
        last = performance.now();
        attachStream();
      },
    },
  );
}

function stop() {
  if (stopRaf) {
    stopRaf();
    stopRaf = null;
  }
  detachStream();
  frame.level = 0;
  frame.bass = 0;
  frame.size = 0;
}

export function paintEffectStill(paint: Painter) {
  readColors();
  paint({ ...frame, t: 1.3, level: 0.35, bass: 0.35, size: 0 });
}

export function watchEffectFrames(paint: Painter): () => void {
  readColors();
  painters.add(paint);
  if (painters.size === 1) start();
  return () => {
    painters.delete(paint);
    if (painters.size === 0) stop();
  };
}
