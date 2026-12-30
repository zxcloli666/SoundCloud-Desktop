import { nextVisibleFrame } from '../core/visibility';
import { rpc } from './rpc';
import { watchSlice } from './useSlice';

const SCROLL_END_MS = 150;
const RESTORE_TIMEOUT_MS = 2500;

export type ScrollField = 'pageTop' | 'listTop';

export function bindScrollSync(
  el: HTMLElement,
  field: ScrollField,
  pathname: string,
  onRestored?: () => void,
): () => void {
  let disposed = false;
  let restoring = true;
  let applying = false;
  let restoreFrame: (() => void) | null = null;
  let appliedFrame: (() => void) | null = null;
  let target = 0;
  let lastSent = -1;
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let stopWatch: (() => void) | null = null;
  let ro: ResizeObserver | null = null;
  let mo: MutationObserver | null = null;
  let restoreDeadline: ReturnType<typeof setTimeout> | null = null;

  const endRestore = () => {
    restoring = false;
    restoreFrame?.();
    restoreFrame = null;
    if (stopWatch) {
      stopWatch();
      stopWatch = null;
    }
    if (ro) {
      ro.disconnect();
      ro = null;
    }
    if (mo) {
      mo.disconnect();
      mo = null;
    }
    if (restoreDeadline !== null) {
      clearTimeout(restoreDeadline);
      restoreDeadline = null;
    }
  };

  const applyTarget = () => {
    if (disposed || !restoring || target <= 0) return;
    const top = el.scrollTop;
    if (Math.abs(top - target) <= 1) {
      lastSent = Math.round(top);
      endRestore();
      return;
    }
    const maxScroll = Math.max(0, el.scrollHeight - el.clientHeight);
    if (maxScroll <= 0) return;
    const clamped = Math.min(target, maxScroll);
    if (Math.abs(top - clamped) < 0.5) return;
    applying = true;
    el.scrollTop = clamped;
    lastSent = Math.round(clamped);
    appliedFrame?.();
    appliedFrame = nextVisibleFrame(() => {
      appliedFrame = null;
      applying = false;
      if (!disposed) onRestored?.();
    });
    if (maxScroll >= target - 1) {
      endRestore();
    }
  };

  const scheduleRestore = () => {
    if (disposed || !restoring || restoreFrame) return;
    restoreFrame = nextVisibleFrame(() => {
      restoreFrame = null;
      applyTarget();
    });
  };

  const onUserInput = () => {
    if (restoring) endRestore();
  };

  const flushSave = () => {
    saveTimer = null;
    if (disposed) return;
    const next = Math.round(el.scrollTop);
    if (next === lastSent) return;
    lastSent = next;
    const args =
      field === 'pageTop'
        ? { pathname, page_top: next, list_top: null }
        : { pathname, page_top: null, list_top: next };
    void rpc('ui.set_scroll', args).catch(() => {});
  };

  const onScroll = () => {
    if (disposed || applying) return;
    if (saveTimer !== null) clearTimeout(saveTimer);
    saveTimer = setTimeout(flushSave, SCROLL_END_MS);
  };

  stopWatch = watchSlice('ui.scroll', (saved) => {
    if (disposed || !restoring || saved === undefined) return;
    if (saved.pathname !== pathname) {
      endRestore();
      return;
    }
    const desired = Math.round(field === 'pageTop' ? saved.page_top : saved.list_top);
    if (desired <= 0) {
      endRestore();
      return;
    }
    target = desired;
    scheduleRestore();
    if (restoring && !ro) {
      ro = new ResizeObserver(scheduleRestore);
      ro.observe(el);
      if (el.firstElementChild) ro.observe(el.firstElementChild);
      mo = new MutationObserver(() => {
        if (el.firstElementChild) ro?.observe(el.firstElementChild);
        scheduleRestore();
      });
      mo.observe(el, { childList: true, subtree: true });
      restoreDeadline = setTimeout(endRestore, RESTORE_TIMEOUT_MS);
    }
  });

  el.addEventListener('scroll', onScroll, { passive: true });
  el.addEventListener('wheel', onUserInput, { passive: true });
  el.addEventListener('pointerdown', onUserInput, { passive: true });

  return () => {
    disposed = true;
    appliedFrame?.();
    endRestore();
    if (saveTimer !== null) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    el.removeEventListener('scroll', onScroll);
    el.removeEventListener('wheel', onUserInput);
    el.removeEventListener('pointerdown', onUserInput);
  };
}
