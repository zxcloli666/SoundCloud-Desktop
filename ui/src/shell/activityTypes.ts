import type { ExportFormat, ExportStatus, SleepKind, SyncPhase } from '../core/gen/rpc';

export type Pair = { done: number; total: number };
export type SyncInfo = { phase: SyncPhase; pending: number };
export type UpdateDl = { done: number; total: number | null };
export type RoomInfo = { title: string; onlineCount: number };
export type SleepInfo = { kind: SleepKind; endsAt: number | null };
export type ExportInfo = {
  title: string;
  format: ExportFormat;
  status: ExportStatus;
  cancelling: boolean;
  done: number;
  total: number;
  failed: number;
  skipped: number;
};

export const samePair = (a: Pair | null, b: Pair | null) =>
  a === b || (Boolean(a && b) && a!.done === b!.done && a!.total === b!.total);

export const sameSync = (a: SyncInfo | null, b: SyncInfo | null) =>
  a === b || (Boolean(a && b) && a!.phase === b!.phase && a!.pending === b!.pending);

export const sameUpdate = (a: UpdateDl | null, b: UpdateDl | null) =>
  a === b || (Boolean(a && b) && a!.done === b!.done && a!.total === b!.total);

export const sameRoom = (a: RoomInfo | null, b: RoomInfo | null) =>
  a === b || (Boolean(a && b) && a!.title === b!.title && a!.onlineCount === b!.onlineCount);

export const sameSleep = (a: SleepInfo | null, b: SleepInfo | null) =>
  a === b || (Boolean(a && b) && a!.kind === b!.kind && a!.endsAt === b!.endsAt);

export const sameExport = (a: ExportInfo | null, b: ExportInfo | null) =>
  a === b ||
  (Boolean(a && b) &&
    a!.title === b!.title &&
    a!.format === b!.format &&
    a!.status === b!.status &&
    a!.cancelling === b!.cancelling &&
    a!.done === b!.done &&
    a!.total === b!.total &&
    a!.failed === b!.failed &&
    a!.skipped === b!.skipped);
