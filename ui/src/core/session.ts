import type { ServerMsg } from './gen/rpc';
import * as store from './store';

export function hydrateBoot(): boolean {
  const el = document.getElementById('scd-boot');
  if (!el) return false;
  const raw = el.textContent;
  el.remove();
  if (!raw) return false;
  try {
    const parsed = JSON.parse(raw) as ServerMsg;
    if (parsed && parsed.type === 'snapshot' && Array.isArray(parsed.slices)) {
      store.replace(parsed);
      return true;
    }
  } catch {}
  return false;
}

export async function login(): Promise<void> {
  const token = new URLSearchParams(location.hash.slice(1)).get('t');
  if (!token) return;
  history.replaceState(null, '', location.pathname + location.search);
  const response = await fetch('/auth', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ token }),
    credentials: 'same-origin',
  });
  if (!response.ok) throw new Error(`login refused: ${response.status}`);
}
