import { useEffect, useReducer } from 'react';

export function useLongWait(since: number | null, longAt: number | null) {
  const [, wake] = useReducer((n: number) => n + 1, 0);
  const left = longAt == null ? 0 : Math.max(0, longAt - Date.now());

  useEffect(() => {
    if (longAt == null) return;
    const ms = Math.max(0, longAt - Date.now());
    if (ms <= 0) return;
    const timer = window.setTimeout(wake, ms);
    return () => window.clearTimeout(timer);
  }, [longAt]);

  return { long: left <= 0, from: since ?? 0 };
}
