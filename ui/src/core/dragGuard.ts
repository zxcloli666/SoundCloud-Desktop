const NO_DRAG_SELECTOR = [
  '[data-no-drag]',
  '[role="slider"]',
  'input',
  'textarea',
  'select',
  '[contenteditable="true"]',
  '[contenteditable=""]',
  '[data-ui="seek"]',
  '[data-ui="volume"]',
].join(',');

const CONTROL_SELECTOR = 'button, a';

type ElementLike = {
  parentElement: ElementLike | null;
  isConnected?: boolean;
  closest: (selector: string) => ElementLike | null;
  getAttribute: (name: string) => string | null;
  setAttribute: (name: string, value: string) => void;
  hasAttribute: (name: string) => boolean;
  contains: (node: unknown) => boolean;
};

type DragEventLike = Event & {
  target: EventTarget | null;
  button?: number;
};

type EventSourceLike = {
  addEventListener: (
    type: string,
    listener: EventListener,
    options?: boolean | AddEventListenerOptions,
  ) => void;
  removeEventListener: (
    type: string,
    listener: EventListener,
    options?: boolean | AddEventListenerOptions,
  ) => void;
};

function isElementLike(target: unknown): target is ElementLike {
  return (
    typeof target === 'object' &&
    target !== null &&
    typeof (target as ElementLike).closest === 'function' &&
    typeof (target as ElementLike).getAttribute === 'function'
  );
}

function closestElement(target: EventTarget | null): ElementLike | null {
  if (isElementLike(target)) return target;
  if (
    typeof target === 'object' &&
    target !== null &&
    'parentElement' in target &&
    isElementLike((target as { parentElement: unknown }).parentElement)
  ) {
    return (target as { parentElement: ElementLike }).parentElement;
  }
  return null;
}

export function shouldBlockDragFromTarget(target: unknown): boolean {
  const el = closestElement(target as EventTarget | null);
  if (!el) return true;
  if (el.closest(NO_DRAG_SELECTOR)) return true;

  const draggableHost = el.closest('[draggable="true"]');
  if (!draggableHost) return false;

  if (draggableHost.hasAttribute('data-drag-ignore-controls')) {
    const control = el.closest(CONTROL_SELECTOR);
    if (control && control !== draggableHost && draggableHost.contains(control)) {
      return true;
    }
  }
  return false;
}

export function installDragGuard(
  doc: EventSourceLike = document,
  win: EventSourceLike = window,
): () => void {
  const suspended = new Set<ElementLike>();
  let blocked = false;

  const restore = () => {
    if (suspended.size === 0 && !blocked) return;
    for (const node of suspended) {
      if (node.isConnected !== false) {
        node.setAttribute('draggable', 'true');
      }
    }
    suspended.clear();
    blocked = false;
  };

  const suspendDraggableAncestors = (start: ElementLike) => {
    let cur: ElementLike | null = start;
    while (cur) {
      if (cur.getAttribute('draggable') === 'true') {
        cur.setAttribute('draggable', 'false');
        suspended.add(cur);
      }
      cur = cur.parentElement;
    }
  };

  const onPressStart: EventListener = (rawEvent) => {
    const event = rawEvent as DragEventLike;
    if (typeof event.button === 'number' && event.button !== 0) return;
    if (event.type === 'mousedown' && (blocked || suspended.size > 0)) return;
    restore();
    const el = closestElement(event.target);
    if (!el) {
      blocked = true;
      return;
    }
    if (shouldBlockDragFromTarget(el)) {
      blocked = true;
      suspendDraggableAncestors(el);
    }
  };

  const onDragStart: EventListener = (rawEvent) => {
    const event = rawEvent as DragEventLike;
    if (blocked || shouldBlockDragFromTarget(event.target)) {
      event.preventDefault();
      event.stopImmediatePropagation();
      return;
    }
    const el = isElementLike(event.target) ? event.target : null;
    if (el?.getAttribute('draggable') !== 'true') {
      event.preventDefault();
    }
  };

  doc.addEventListener('pointerdown', onPressStart, true);
  doc.addEventListener('mousedown', onPressStart, true);
  doc.addEventListener('dragstart', onDragStart, true);
  win.addEventListener('pointerup', restore, true);
  win.addEventListener('pointercancel', restore, true);
  win.addEventListener('mouseup', restore, true);
  win.addEventListener('dragend', restore, true);
  win.addEventListener('blur', restore);

  return () => {
    restore();
    doc.removeEventListener('pointerdown', onPressStart, true);
    doc.removeEventListener('mousedown', onPressStart, true);
    doc.removeEventListener('dragstart', onDragStart, true);
    win.removeEventListener('pointerup', restore, true);
    win.removeEventListener('pointercancel', restore, true);
    win.removeEventListener('mouseup', restore, true);
    win.removeEventListener('dragend', restore, true);
    win.removeEventListener('blur', restore);
  };
}
