import type { BackdropTone } from '../../core/gen/rpc';
import { startVisibleRaf } from '../../core/visibility';

const SWEEP_MS = 18_000;
const SWEEP_TRAVEL = 0.62;
const DRIFT_X_MS = 47_000;
const DRIFT_Y_MS = 61_000;
const STILL_T = 7_300;

const SHEEN: Record<BackdropTone, number> = { dark: 0.075, light: 0.22 };

export interface MotionTarget {
  canvas: HTMLCanvasElement;
  image: HTMLElement;
  tone: BackdropTone;
  scale: number;
}

function sweepAt(t: number): number | null {
  const phase = (t % SWEEP_MS) / SWEEP_MS;
  if (phase > SWEEP_TRAVEL) return null;
  const x = phase / SWEEP_TRAVEL;
  return x * x * (3 - 2 * x);
}

function drift(image: HTMLElement, t: number): void {
  const x = Math.sin((t / DRIFT_X_MS) * Math.PI * 2) * 1.6;
  const y = Math.cos((t / DRIFT_Y_MS) * Math.PI * 2) * 1.1;
  image.style.transform = `translate3d(${x.toFixed(3)}%, ${y.toFixed(3)}%, 0) scale(1.07)`;
}

function sweep(
  context: CanvasRenderingContext2D,
  width: number,
  height: number,
  t: number,
  tone: BackdropTone,
): void {
  const at = sweepAt(t);
  if (at === null) return;
  const span = width + height;
  const center = -height + at * (span + height);
  const band = span * 0.22;
  const gradient = context.createLinearGradient(center - band, 0, center + band, height * 0.6);
  const peak = SHEEN[tone] * Math.sin(at * Math.PI);
  gradient.addColorStop(0, 'rgb(255 255 255 / 0)');
  gradient.addColorStop(0.5, `rgb(255 255 255 / ${peak.toFixed(3)})`);
  gradient.addColorStop(1, 'rgb(255 255 255 / 0)');
  context.fillStyle = gradient;
  context.fillRect(0, 0, width, height);
}

function paintCanvas(
  context: CanvasRenderingContext2D,
  canvas: HTMLCanvasElement,
  tone: BackdropTone,
  t: number,
): void {
  context.clearRect(0, 0, canvas.width, canvas.height);
  sweep(context, canvas.width, canvas.height, t, tone);
}

export function paintMotion(target: MotionTarget, t: number): void {
  drift(target.image, t);
  const context = target.canvas.getContext('2d');
  if (!context) return;
  paintCanvas(context, target.canvas, target.tone, t);
}

export function paintStill(target: MotionTarget): void {
  drift(target.image, STILL_T);
  const context = target.canvas.getContext('2d');
  if (!context) return;
  paintCanvas(context, target.canvas, target.tone, STILL_T);
}

export function fitCanvas(target: MotionTarget): boolean {
  const { canvas, scale } = target;
  const width = Math.max(1, Math.round(canvas.clientWidth * scale));
  const height = Math.max(1, Math.round(canvas.clientHeight * scale));
  if (canvas.width === width && canvas.height === height) return false;
  canvas.width = width;
  canvas.height = height;
  return true;
}

export function runMotion(target: MotionTarget, fps: number): () => void {
  const step = 1000 / fps;
  const context = target.canvas.getContext('2d');
  let last = 0;
  let sweepVisible: boolean | null = null;
  return startVisibleRaf(
    (now) => {
      if (now - last < step - 2) return;
      last = last === 0 ? now : now - ((now - last) % step);
      drift(target.image, now);
      if (!context) return;
      const active = sweepAt(now) !== null;
      if (!active && sweepVisible === false) return;
      paintCanvas(context, target.canvas, target.tone, now);
      sweepVisible = active;
    },
    {
      onShow: () => {
        last = 0;
        sweepVisible = null;
      },
    },
  );
}
