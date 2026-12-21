import { useState } from 'react';
import { useVisibleInterval } from '../../core';

export function useShopNow(active: boolean, intervalMs = 30_000): number {
  const [nowMs, setNowMs] = useState(() => Date.now());
  useVisibleInterval(active, () => setNowMs(Date.now()), intervalMs, true);
  return nowMs;
}
