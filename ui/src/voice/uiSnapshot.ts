import type {
  UiRoute,
  VoiceControlRole,
  VoiceScreen,
  VoiceScreenControl,
  VoiceScreenRow,
} from '../core/gen/rpc';
import * as store from '../core/store';

const INTERACTIVE =
  'button, a[href], input, textarea, select, [role="button"], [role="link"], [role="tab"], [role="switch"], [role="checkbox"], [role="radio"], [role="menuitem"], [role="menuitemcheckbox"], [role="option"], [role="slider"], [role="combobox"]';
const DIALOGS = '[role="dialog"],[role="alertdialog"],[aria-modal="true"]';
const POPUPS = '[role="menu"],[role="listbox"]';
const TRACK_ROWS =
  '[data-voice-track], [data-ui="track-row"], [data-ui="track-card"], [data-ui="wave-row"], [data-ui="up-next-row"]';
export const MAIN_SELECTOR = '[data-ui="main"]';
const EDGE = 8;
const TRACKS_SHOWN = 20;
const CONTROLS_SHOWN = 40;

let refSeq = 0;
const elToRef = new WeakMap<HTMLElement, string>();
const refToEl = new Map<string, HTMLElement>();
const rowToEl = new Map<number, HTMLElement>();

export function elementByRef(target: string): HTMLElement | undefined {
  return refToEl.get(target);
}

export function rowByNumber(n: number): HTMLElement | undefined {
  return rowToEl.get(n);
}

function forgetGone() {
  for (const [key, el] of refToEl) {
    if (!el.isConnected) refToEl.delete(key);
  }
}

function refFor(el: HTMLElement): string {
  const existing = elToRef.get(el);
  if (existing) {
    refToEl.set(existing, el);
    return existing;
  }
  refSeq += 1;
  const id = `c${refSeq}`;
  elToRef.set(el, id);
  refToEl.set(id, el);
  return id;
}

function shown(el: HTMLElement): boolean {
  const rect = el.getBoundingClientRect();
  if (rect.width < 1 || rect.height < 1) return false;
  if (rect.bottom < 0 || rect.top > window.innerHeight) return false;
  if (rect.right < 0 || rect.left > window.innerWidth) return false;
  const style = getComputedStyle(el);
  return style.visibility !== 'hidden' && style.display !== 'none';
}

function roleOf(el: HTMLElement): VoiceControlRole {
  const role = el.getAttribute('role');
  if (role === 'tab') return 'tab';
  if (role === 'switch') return 'switch';
  if (role === 'checkbox') return 'checkbox';
  if (role === 'option') return 'option';
  if (role === 'menuitem' || role === 'menuitemcheckbox') return 'menuitem';
  if (role === 'slider') return 'slider';
  if (role === 'link') return 'link';
  if (role === 'combobox') return 'select';
  const tag = el.tagName.toLowerCase();
  if (tag === 'a') return 'link';
  if (tag === 'select') return 'select';
  if (tag === 'textarea') return 'field';
  if (tag === 'input') {
    const type = (el as HTMLInputElement).type;
    if (type === 'checkbox') return 'checkbox';
    if (type === 'range') return 'slider';
    return 'field';
  }
  return 'button';
}

function labelOf(el: HTMLElement): string {
  const aria = el.getAttribute('aria-label');
  if (aria?.trim()) return aria.trim();
  const labelledBy = el.getAttribute('aria-labelledby');
  if (labelledBy) {
    const text = labelledBy
      .split(/\s+/)
      .map((id) => document.getElementById(id)?.textContent?.trim() ?? '')
      .filter(Boolean)
      .join(' ');
    if (text) return text;
  }
  const title = el.getAttribute('title');
  if (title?.trim()) return title.trim();
  const inner = el.textContent?.trim();
  if (inner) return inner;
  if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
    if (el.placeholder?.trim()) return el.placeholder.trim();
  }
  const label = el.closest('label');
  return label?.textContent?.trim() ?? '';
}

function rootOf(): { root: HTMLElement; dialog?: string } | null {
  const dialogs = Array.from(document.querySelectorAll<HTMLElement>(DIALOGS)).filter(shown);
  const top = dialogs.at(-1);
  if (top) {
    const heading = top.querySelector<HTMLElement>('h1,h2,[role="heading"]');
    const dialog =
      top.getAttribute('aria-label')?.trim() || heading?.textContent?.trim() || 'dialog';
    return { root: top, dialog };
  }
  const main = document.querySelector<HTMLElement>(MAIN_SELECTOR);
  return main ? { root: main } : null;
}

function readControls(root: HTMLElement): VoiceScreenControl[] {
  const controls: VoiceScreenControl[] = [];
  const seen = new Set<HTMLElement>();
  const scopes: HTMLElement[] = [
    ...Array.from(document.querySelectorAll<HTMLElement>(POPUPS)).filter(shown),
    root,
  ];
  for (const scope of scopes) {
    for (const el of scope.querySelectorAll<HTMLElement>(INTERACTIVE)) {
      if (controls.length >= CONTROLS_SHOWN) return controls;
      if (seen.has(el)) continue;
      seen.add(el);
      if (el.closest('[data-voice-track], [data-ui="voice-island"]')) continue;
      if (el.closest('[aria-hidden="true"], [inert]')) continue;
      if ((el as HTMLButtonElement).disabled || el.getAttribute('aria-disabled') === 'true') {
        continue;
      }
      if (!shown(el)) continue;
      const label = labelOf(el);
      if (!label) continue;
      const role = roleOf(el);
      const item: VoiceScreenControl = { ref: refFor(el), role, label };
      if (role === 'checkbox' || role === 'switch') {
        item.on =
          el instanceof HTMLInputElement ? el.checked : el.getAttribute('aria-checked') === 'true';
      } else if (role === 'field' || role === 'slider' || role === 'select') {
        const val =
          el instanceof HTMLInputElement ||
          el instanceof HTMLTextAreaElement ||
          el instanceof HTMLSelectElement
            ? el.value
            : (el.getAttribute('aria-valuenow') ?? '');
        if (val) item.value = val;
      }
      if (el.getAttribute('aria-current') || el.getAttribute('aria-selected') === 'true') {
        item.current = true;
      }
      controls.push(item);
    }
  }
  return controls;
}

function readTracks(root: HTMLElement): VoiceScreenRow[] {
  rowToEl.clear();
  const rows: VoiceScreenRow[] = [];
  const seen = new Set<string>();
  for (const el of root.querySelectorAll<HTMLElement>(TRACK_ROWS)) {
    if (rows.length >= TRACKS_SHOWN) break;
    if (!shown(el)) continue;
    const title =
      el.querySelector<HTMLElement>('[data-ui="track-title"]')?.textContent?.trim() ||
      el.getAttribute('aria-label')?.trim() ||
      '';
    if (!title) continue;
    const artist =
      el.querySelector<HTMLElement>('[data-ui="artist-name"]')?.textContent?.trim() || '';
    const id =
      el.getAttribute('data-urn') || el.getAttribute('data-voice-track') || `${title}|${artist}`;
    if (seen.has(id)) continue;
    seen.add(id);
    const n = rows.length + 1;
    rowToEl.set(n, el);
    const playing = el.classList.contains('is-playing') || undefined;
    rows.push({ n, title, artist, id, playing });
  }
  return rows;
}

export function readScreen(): VoiceScreen | null {
  forgetGone();
  const found = rootOf();
  if (!found) return null;
  const route = store.get('ui.route') as UiRoute | undefined;
  const page = route?.page || 'home';
  const heading = found.root.querySelector<HTMLElement>('h1,h2,[role="heading"]');
  const title = heading?.textContent?.trim() || document.title || page;
  const main = document.querySelector<HTMLElement>(MAIN_SELECTOR);
  const more_below =
    !found.dialog && Boolean(main && main.scrollTop + main.clientHeight < main.scrollHeight - EDGE);
  return {
    page,
    title,
    dialog: found.dialog,
    tracks: readTracks(found.root),
    controls: readControls(found.root),
    more_below,
  };
}
