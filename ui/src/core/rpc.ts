import type { BytesMethods, Methods, RpcError } from './gen/rpc';

export const RPC_WARN_MS = 1500;

export class RpcFailure extends Error {
  constructor(
    readonly code: string,
    message: string,
    readonly status: number,
  ) {
    super(message);
  }
}

type Args<M extends keyof Methods> = Methods[M]['args'] extends null ? [] : [Methods[M]['args']];

export async function rpc<M extends keyof Methods>(
  method: M,
  ...args: Args<M>
): Promise<Methods[M]['out']> {
  const run = async () => {
    const response = await fetch(`/rpc/${method}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(args[0] ?? null),
      credentials: 'same-origin',
    });
    return answer(response);
  };
  if (method === 'diag.log') return run();
  return trackSlow(method, run);
}

export async function rpcBytes<M extends keyof BytesMethods>(
  method: M,
  body: BytesMethods[M]['body'],
  headers: BytesMethods[M]['headers'],
): Promise<BytesMethods[M]['out']> {
  return trackSlow(method, async () => {
    const sent = new Headers(headers as Record<string, string>);
    sent.set('content-type', 'application/octet-stream');
    const response = await fetch(`/rpc/${method}`, {
      method: 'POST',
      headers: sent,
      body,
      credentials: 'same-origin',
    });
    return answer(response);
  });
}

async function trackSlow<T>(method: string, run: () => Promise<T>): Promise<T> {
  const startedAt = performance.now();
  const timer = window.setTimeout(() => {
    warnSlow(`[Perf] Slow rpc still running: ${method} (${RPC_WARN_MS}ms+)`);
  }, RPC_WARN_MS);
  try {
    return await run();
  } finally {
    window.clearTimeout(timer);
    const elapsed = performance.now() - startedAt;
    if (elapsed > RPC_WARN_MS) {
      warnSlow(`[Perf] Slow rpc finished: ${method} (${Math.round(elapsed)}ms)`);
    }
  }
}

function warnSlow(message: string) {
  void rpc('diag.log', { level: 'warn', message }).catch(() => undefined);
}

async function answer(response: Response) {
  if (!response.ok) {
    const error: RpcError | null = await response.json().catch(() => null);
    throw new RpcFailure(
      error?.code ?? 'http',
      error?.message ?? response.statusText,
      response.status,
    );
  }
  return response.json();
}
