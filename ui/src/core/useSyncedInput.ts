import { useCallback, useEffect, useRef, useState } from 'react';

const MAX_IN_FLIGHT = 16;

export function useSyncedInput(
  remote: string,
  onCommit: (value: string, immediate: boolean) => void,
  debounceMs = 120,
) {
  const [value, setLocalValue] = useState(remote);
  const prevRemoteRef = useRef(remote);
  const inFlightRef = useRef<string[]>([]);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const commitRef = useRef(onCommit);
  commitRef.current = onCommit;

  useEffect(() => {
    if (remote === prevRemoteRef.current) return;
    prevRemoteRef.current = remote;
    const idx = inFlightRef.current.indexOf(remote);
    if (idx !== -1) {
      inFlightRef.current.splice(0, idx + 1);
      return;
    }
    if (timerRef.current !== null) {
      clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    inFlightRef.current.length = 0;
    setLocalValue(remote);
  }, [remote]);

  useEffect(
    () => () => {
      if (timerRef.current !== null) clearTimeout(timerRef.current);
    },
    [],
  );

  const send = useCallback((next: string, immediate: boolean) => {
    const queue = inFlightRef.current;
    const expected = queue.length > 0 ? queue[queue.length - 1] : prevRemoteRef.current;
    if (next !== expected) {
      queue.push(next);
      if (queue.length > MAX_IN_FLIGHT) {
        queue.splice(0, queue.length - MAX_IN_FLIGHT);
      }
    }
    commitRef.current(next, immediate);
  }, []);

  const setValue = useCallback(
    (next: string) => {
      setLocalValue(next);
      if (timerRef.current !== null) clearTimeout(timerRef.current);
      timerRef.current = setTimeout(() => {
        timerRef.current = null;
        send(next, false);
      }, debounceMs);
    },
    [debounceMs, send],
  );

  const commitNow = useCallback(
    (next: string) => {
      if (timerRef.current !== null) {
        clearTimeout(timerRef.current);
        timerRef.current = null;
      }
      setLocalValue(next);
      send(next, true);
    },
    [send],
  );

  return { value, setValue, commitNow };
}
