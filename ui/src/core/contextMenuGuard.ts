const TEXT_INPUT_TYPES = new Set([
  '',
  'text',
  'search',
  'url',
  'tel',
  'email',
  'password',
  'number',
]);

type TargetLike = {
  tagName?: string;
  type?: string;
  isContentEditable?: boolean;
  closest?: (selector: string) => unknown;
};

export function isEditableContextTarget(target: unknown): boolean {
  if (!target || typeof target !== 'object') return false;
  const el = target as TargetLike;
  if (el.isContentEditable) return true;
  const tag = (el.tagName ?? '').toUpperCase();
  if (tag === 'TEXTAREA') return true;
  if (tag === 'INPUT') {
    const type = (el.type ?? '').toLowerCase();
    return TEXT_INPUT_TYPES.has(type);
  }
  if (typeof el.closest === 'function') {
    if (el.closest('textarea, [contenteditable="true"], [contenteditable=""]')) {
      return true;
    }
  }
  return false;
}

function hasSelectionAtPoint(win: Window, x: number, y: number): boolean {
  const sel = win.getSelection?.();
  if (!sel || sel.isCollapsed || !sel.toString().trim()) return false;
  for (let i = 0; i < sel.rangeCount; i += 1) {
    const rects = sel.getRangeAt(i).getClientRects();
    for (let j = 0; j < rects.length; j += 1) {
      const r = rects[j];
      if (r && x >= r.left - 4 && x <= r.right + 4 && y >= r.top - 4 && y <= r.bottom + 4) {
        return true;
      }
    }
  }
  return false;
}

export function shouldAllowNativeContextMenu(
  target: EventTarget | null,
  x: number,
  y: number,
  win: Window = window,
): boolean {
  const element =
    typeof Node !== 'undefined' &&
    typeof Element !== 'undefined' &&
    target instanceof Node &&
    !(target instanceof Element)
      ? target.parentElement
      : target;
  if (isEditableContextTarget(element)) return true;
  return hasSelectionAtPoint(win, x, y);
}

export function installContextMenuGuard(win: Window = window): () => void {
  const onContextMenu = (event: MouseEvent) => {
    if (event.defaultPrevented) return;
    if (shouldAllowNativeContextMenu(event.target, event.clientX, event.clientY, win)) return;
    event.preventDefault();
  };
  win.addEventListener('contextmenu', onContextMenu);
  return () => win.removeEventListener('contextmenu', onContextMenu);
}
