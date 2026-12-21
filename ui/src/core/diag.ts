import type { DiagErrorKind, DiagLogLevel } from './gen/rpc';
import { rpc } from './rpc';
import { startVisibleInterval } from './visibility';

export const EVENT_LOOP_TICK_MS = 1000;
export const EVENT_LOOP_WARN_MS = 500;
export const DUPLICATE_WINDOW_MS = 5000;
export const NOISE = /ResizeObserver loop/;
const MAX_DEDUPE_ENTRIES = 128;

let started = false;
const lastReported = new Map<string, number>();

export interface ReportDetails {
  context?: Record<string, string>;
  trace?: string | null;
  componentStack?: string | null;
}

export function logDiag(level: DiagLogLevel, message: string) {
  void rpc('diag.log', { level, message }).catch(() => undefined);
}

function pruneReported(now: number) {
  for (const [key, at] of lastReported) {
    if (now - at >= DUPLICATE_WINDOW_MS) {
      lastReported.delete(key);
    }
  }
  while (lastReported.size >= MAX_DEDUPE_ENTRIES) {
    const oldest = lastReported.keys().next().value;
    if (oldest === undefined) break;
    lastReported.delete(oldest);
  }
}

export function reportUiError(kind: DiagErrorKind, error: unknown, details: ReportDetails = {}) {
  const failure = error instanceof Error ? error : new Error(String(error));
  if (NOISE.test(failure.message)) return;
  const key = `${kind}|${failure.message}`;
  const now = Date.now();
  const prev = lastReported.get(key);
  if (prev !== undefined && now - prev < DUPLICATE_WINDOW_MS) return;
  pruneReported(now);
  lastReported.set(key, now);
  void rpc('diag.report_error', {
    kind,
    message: failure.message,
    stack: failure.stack ?? null,
    component_stack: details.componentStack ?? null,
    trace: details.trace ?? null,
    context: {
      route: `${location.pathname}${location.search}`,
      ...details.context,
    },
  }).catch(() => undefined);
}

export function setupUiDiag() {
  if (started) return;
  started = true;

  logDiag('info', '[Perf] UI watchdog started');

  let expectedAt = performance.now() + EVENT_LOOP_TICK_MS;
  startVisibleInterval(
    () => {
      const now = performance.now();
      const lag = now - expectedAt;
      expectedAt = now + EVENT_LOOP_TICK_MS;

      if (lag > EVENT_LOOP_WARN_MS) {
        logDiag('warn', `[Perf] UI event loop lag detected: ${Math.round(lag)}ms`);
      }
    },
    EVENT_LOOP_TICK_MS,
    {
      onShow: () => {
        expectedAt = performance.now() + EVENT_LOOP_TICK_MS;
      },
    },
  );

  window.addEventListener('error', (event) => {
    const message = event.message || String(event.error ?? 'Unknown error');
    logDiag('error', `[UI] Unhandled error: ${message}`);
    reportUiError('unhandled', event.error ?? message);
  });

  window.addEventListener('unhandledrejection', (event) => {
    logDiag('error', `[UI] Unhandled rejection: ${String(event.reason)}`);
    reportUiError('rejection', event.reason);
  });
}
