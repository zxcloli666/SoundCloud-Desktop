import type { PlayerClock } from '../core/gen/rpc';

export function extrapolatePosition(
  clock: PlayerClock | undefined,
  durationSec: number,
  nowMs: number = Date.now(),
): number {
  if (!clock) return 0;
  const elapsed = clock.playing ? Math.max(0, (nowMs - clock.at) / 1000) * (clock.rate || 1) : 0;
  const raw = Math.max(0, clock.pos + elapsed);
  return durationSec > 0 ? Math.min(raw, durationSec) : raw;
}

export function formatTime(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds <= 0) return '0:00';
  const total = Math.floor(seconds);
  const mins = Math.floor(total / 60);
  const secs = total % 60;
  return `${mins}:${secs < 10 ? '0' : ''}${secs}`;
}

export function formatSignedDelta(deltaSeconds: number): string {
  const rounded = Math.round(deltaSeconds);
  const sign = rounded >= 0 ? '+' : '-';
  return `${sign}${formatTime(Math.abs(rounded))}`;
}

export function formatCountdown(ms: number): string {
  const totalSec = Math.max(0, Math.ceil(ms / 1000));
  const hours = Math.floor(totalSec / 3600);
  const mins = Math.floor((totalSec % 3600) / 60);
  const secs = totalSec % 60;
  if (hours > 0) {
    return `${hours}:${mins < 10 ? '0' : ''}${mins}:${secs < 10 ? '0' : ''}${secs}`;
  }
  return `${mins}:${secs < 10 ? '0' : ''}${secs}`;
}
