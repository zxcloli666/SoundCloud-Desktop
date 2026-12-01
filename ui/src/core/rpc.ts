import type { BytesMethods, Methods, RpcError } from './gen/rpc';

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
  return answer(response);
}

export async function rpcBytes<M extends keyof BytesMethods>(
  method: M,
  body: BytesMethods[M]['body'],
  headers: BytesMethods[M]['headers'],
): Promise<BytesMethods[M]['out']> {
  const sent = new Headers(headers as Record<string, string>);
  sent.set('content-type', 'application/octet-stream');
  const response = await fetch(`/rpc/${method}`, {
    method: 'POST',
    headers: sent,
    body,
    credentials: 'same-origin',
  });
  return answer(response);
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
