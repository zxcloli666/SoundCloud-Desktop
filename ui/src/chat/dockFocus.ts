const DOCK_COMPOSER_SELECTOR = '[data-ui="chat-dock"] [data-ui="chat-composer-input"]';
const BLOCKING_OVERLAY_SELECTOR =
  '[role="dialog"], [role="alertdialog"], [role="menu"], [data-ui="lightbox"]';

export function isEditableTarget(el: EventTarget | null): boolean {
  return (
    el instanceof HTMLInputElement ||
    el instanceof HTMLTextAreaElement ||
    (el instanceof HTMLElement && el.isContentEditable)
  );
}

export function hasBlockingOverlay(): boolean {
  return document.querySelector(BLOCKING_OVERLAY_SELECTOR) !== null;
}

export function findDockComposer(): HTMLTextAreaElement | null {
  const el = document.querySelector(DOCK_COMPOSER_SELECTOR);
  if (!(el instanceof HTMLTextAreaElement) || el.disabled || el.readOnly) {
    return null;
  }
  return el;
}

export function focusIfDockComposer(el: HTMLTextAreaElement | null): boolean {
  if (!el || el.disabled || el.readOnly) return false;
  if (!el.closest('[data-ui="chat-dock"]')) return false;
  if (hasBlockingOverlay() || isEditableTarget(document.activeElement)) return false;
  el.focus({ preventScroll: true });
  return true;
}

function isDockTypingKey(event: KeyboardEvent, composer: HTMLTextAreaElement): boolean {
  if (event.isComposing || event.key === 'Process') return true;
  if (event.key === 'Backspace') return composer.value.length > 0;
  return event.key.length === 1 && event.key !== ' ';
}

export function routeKeyToDock(event: KeyboardEvent): boolean {
  if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey) {
    return false;
  }
  if (isEditableTarget(event.target) || isEditableTarget(document.activeElement)) {
    return false;
  }
  if (hasBlockingOverlay()) return false;
  const composer = findDockComposer();
  if (!composer || !isDockTypingKey(event, composer)) return false;
  composer.focus({ preventScroll: true });
  event.stopImmediatePropagation();
  return true;
}
