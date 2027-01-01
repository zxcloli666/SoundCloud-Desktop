import { getCapabilities, rpc } from '../core';
import type { PayIntent } from '../core/gen/rpc';
import { navigate } from '../router';

let pendingOpen = false;

export type StarTab = 'star' | 'style' | 'tags' | 'gift';

export function openStar(opts?: {
  intent?: PayIntent | null;
  plan?: string | null;
  offerId?: string | null;
  tab?: StarTab;
}) {
  if (!getCapabilities().payments) return;
  if (opts?.tab === 'style') {
    navigate('/star?tab=style');
    return;
  }
  if (opts?.tab === 'tags') {
    navigate('/star?tab=tags');
    return;
  }
  if (opts?.tab === 'gift') {
    navigate('/star?tab=gift');
    return;
  }
  pendingOpen = true;
  void rpc('pay.open', {
    intent: opts?.intent ?? null,
    plan: opts?.plan ?? null,
    offer_id: opts?.offerId ?? null,
  }).catch(() => {});
  navigate('/star');
}

export function consumePendingOpen(): boolean {
  const was = pendingOpen;
  pendingOpen = false;
  return was;
}
