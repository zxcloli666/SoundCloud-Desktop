import { useEffect, useRef, useSyncExternalStore } from 'react';

type VisibilityListener = (visible: boolean) => void;

const listeners = new Set<VisibilityListener>();
let bound = false;

export function isPageVisible(): boolean {
  return typeof document === 'undefined' || document.visibilityState !== 'hidden';
}

function notify() {
  const visible = isPageVisible();
  for (const listener of listeners) listener(visible);
}

export function subscribeVisibility(listener: VisibilityListener): () => void {
  listeners.add(listener);
  if (!bound && typeof document !== 'undefined') {
    document.addEventListener('visibilitychange', notify);
    bound = true;
  }
  return () => {
    listeners.delete(listener);
    if (bound && listeners.size === 0 && typeof document !== 'undefined') {
      document.removeEventListener('visibilitychange', notify);
      bound = false;
    }
  };
}

function subscribeStore(onChange: () => void): () => void {
  return subscribeVisibility(() => onChange());
}

export function usePageVisible(): boolean {
  return useSyncExternalStore(subscribeStore, isPageVisible, () => true);
}

export function startVisibleRaf(
  frame: (now: number) => void,
  opts?: { onHide?: () => void; onShow?: () => void },
): () => void {
  let raf = 0;
  let stopped = false;

  const stop = () => {
    if (raf !== 0) {
      cancelAnimationFrame(raf);
      raf = 0;
    }
  };

  const tick = (now: number) => {
    raf = 0;
    if (stopped || !isPageVisible()) return;
    frame(now);
    if (!stopped && isPageVisible()) {
      raf = requestAnimationFrame(tick);
    }
  };

  const start = () => {
    if (stopped || raf !== 0 || !isPageVisible()) return;
    raf = requestAnimationFrame(tick);
  };

  const unsub = subscribeVisibility((visible) => {
    if (visible) {
      opts?.onShow?.();
      start();
    } else {
      stop();
      opts?.onHide?.();
    }
  });

  if (isPageVisible()) {
    start();
  }

  return () => {
    stopped = true;
    stop();
    unsub();
  };
}

export function nextVisibleFrame(frame: () => void): () => void {
  const stop = startVisibleRaf(() => {
    stop();
    frame();
  });
  return stop;
}

export function useVisibleRaf(
  active: boolean,
  frame: (now: number) => void,
  opts?: { onHide?: () => void; onShow?: () => void },
) {
  const frameRef = useRef(frame);
  frameRef.current = frame;
  const onHideRef = useRef(opts?.onHide);
  onHideRef.current = opts?.onHide;
  const onShowRef = useRef(opts?.onShow);
  onShowRef.current = opts?.onShow;

  useEffect(() => {
    if (!active) return;
    return startVisibleRaf((now) => frameRef.current(now), {
      onHide: () => onHideRef.current?.(),
      onShow: () => onShowRef.current?.(),
    });
  }, [active]);
}

export function startVisibleInterval(
  fn: () => void,
  ms: number,
  opts?: { onHide?: () => void; onShow?: () => void },
): () => void {
  let timer = 0;

  const stop = () => {
    if (timer !== 0) {
      window.clearInterval(timer);
      timer = 0;
    }
  };

  const start = () => {
    if (timer !== 0 || !isPageVisible()) return;
    timer = window.setInterval(fn, ms);
  };

  const unsub = subscribeVisibility((visible) => {
    if (visible) {
      opts?.onShow?.();
      start();
    } else {
      stop();
      opts?.onHide?.();
    }
  });

  if (isPageVisible()) {
    start();
  }

  return () => {
    stop();
    unsub();
  };
}

export function useVisibleInterval(active: boolean, fn: () => void, ms: number, runOnShow = true) {
  const fnRef = useRef(fn);
  fnRef.current = fn;

  useEffect(() => {
    if (!active) return;
    if (isPageVisible()) fnRef.current();
    return startVisibleInterval(() => fnRef.current(), ms, {
      onShow: runOnShow ? () => fnRef.current() : undefined,
    });
  }, [active, ms, runOnShow]);
}
