import type { Methods, RpcError } from './gen/rpc';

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
  const response = await fetch(`/rpc/${method}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(args[0] ?? null),
    credentials: 'same-origin',
  });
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
