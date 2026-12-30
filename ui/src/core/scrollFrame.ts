import { nextVisibleFrame } from '../core/visibility';

type View = { top: number; height: number; remaining: number };
type Listener = (view: View) => void;
const observers = new WeakMap<HTMLElement, { group: Set<Listener>; dispose: () => void }>();

export function observeScroll(el: HTMLElement, listener: Listener) {
  let listeners = observers.get(el);
  if (!listeners) {
    const group = new Set<Listener>();
    let frame: (() => void) | null = null;
    const scroll = () => {
      if (frame) return;
      frame = nextVisibleFrame(() => {
        frame = null;
        const top = el.scrollTop;
        const height = el.clientHeight;
        const view = { top, height, remaining: el.scrollHeight - height - top };
        for (const notify of group) notify(view);
      });
    };

    el.addEventListener('scroll', scroll, { passive: true });
    const dispose = () => {
      el.removeEventListener('scroll', scroll);
      frame?.();
      observers.delete(el);
    };
    listeners = { group, dispose };
    observers.set(el, listeners);
  }
  const { group, dispose } = listeners;
  group.add(listener);
  return () => {
    if (group.delete(listener) && !group.size) dispose();
  };
}
