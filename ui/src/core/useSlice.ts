import { useCallback, useContext, useRef, useSyncExternalStore } from 'react';
import { BackgroundScope, isBackgroundFrozen, subscribeBackgroundFreeze } from './backgroundFreeze';
import * as socket from './socket';
import type { SliceKey, Values } from './store';
import * as store from './store';

type Memo<S> = { source: unknown; select: unknown; selected: S };

export function useSlice<K extends SliceKey, S>(
  key: K,
  select: (value: Values[K] | undefined) => S,
  isEqual: (a: S, b: S) => boolean = Object.is,
): S {
  const memo = useRef<Memo<S> | null>(null);
  const background = useContext(BackgroundScope);

  const subscribe = useCallback(
    (changed: () => void) => {
      const stop = store.listen(key, changed);
      const release = socket.hold(key);
      const stopFrozen = background ? subscribeBackgroundFreeze(changed) : null;
      return () => {
        stop();
        release();
        stopFrozen?.();
      };
    },
    [key, background],
  );

  const read = () => {
    const last = memo.current;
    if (background && isBackgroundFrozen() && last) return last.selected;
    const source = store.get(key);
    if (last && last.source === source && last.select === select) return last.selected;
    const selected = select(source as Values[K] | undefined);
    const stable = last && isEqual(last.selected, selected) ? last.selected : selected;
    memo.current = { source, select, selected: stable };
    return stable;
  };

  return useSyncExternalStore(subscribe, read, read);
}

export function watchSlice<K extends SliceKey>(
  key: K,
  listener: (value: Values[K] | undefined) => void,
): () => void {
  const stop = store.listen(key, () => listener(store.get(key) as Values[K] | undefined));
  const release = socket.hold(key);
  listener(store.get(key) as Values[K] | undefined);
  return () => {
    stop();
    release();
  };
}
