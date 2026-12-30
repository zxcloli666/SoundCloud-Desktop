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

export function formatCount(value: number | null | undefined): string {
  if (value == null || !Number.isFinite(value) || value < 0) return '0';
  if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(1).replace(/\.0$/, '')}M`;
  if (value >= 1_000) return `${(value / 1_000).toFixed(1).replace(/\.0$/, '')}K`;
  return String(Math.round(value));
}

export function formatRelativeAge(iso: string | null | undefined): string | null {
  if (!iso) return null;
  const parsed = Date.parse(iso);
  if (!Number.isFinite(parsed)) return null;
  const diffSec = Math.max(0, Math.floor((Date.now() - parsed) / 1000));
  if (diffSec < 3600) return `${Math.max(1, Math.floor(diffSec / 60))}m`;
  if (diffSec < 86_400) return `${Math.floor(diffSec / 3600)}h`;
  return `${Math.floor(diffSec / 86_400)}d`;
}

export function formatDurationLong(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return '0m';
  const totalMins = Math.floor(ms / 60_000);
  const hours = Math.floor(totalMins / 60);
  const mins = totalMins % 60;
  if (hours > 0) return `${hours}h ${mins}m`;
  if (totalMins > 0) return `${totalMins}m`;
  return `${Math.max(1, Math.floor(ms / 1000))}s`;
}

export function formatDateShort(iso: string | null | undefined, lang = 'en'): string {
  if (!iso) return '';
  const parsed = Date.parse(iso);
  if (!Number.isFinite(parsed)) return '';
  try {
    return new Intl.DateTimeFormat(lang, {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
    }).format(new Date(parsed));
  } catch {
    return new Date(parsed).toLocaleDateString();
  }
}

const PENDING_SEEK_MS = 500;

export type PendingSeek = {
  pos: number;
  setAtMs: number;
  clockAtMs: number;
};

export function resolvePendingSeek(
  s: { pendingSeek: PendingSeek | null; clock: PlayerClock | undefined },
  nowMs: number,
  dur: number,
): number | null {
  const pending = s.pendingSeek;
  if (!pending) return null;
  if (nowMs - pending.setAtMs >= PENDING_SEEK_MS) {
    s.pendingSeek = null;
    return null;
  }
  const curClock = s.clock;
  if (curClock && curClock.at !== pending.clockAtMs) {
    const clockPos = extrapolatePosition(curClock, dur, nowMs);
    if (Math.abs(clockPos - pending.pos) <= 1.5) {
      s.pendingSeek = null;
      return null;
    }
  }
  return pending.pos;
}
