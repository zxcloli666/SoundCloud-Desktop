import { rpc } from '../core';
import { navigate } from '../router';

export function closeMenu() {
  void rpc('ui.menu_close').catch(() => {});
}

export async function runItem(id: string) {
  try {
    const outcome = await rpc('ui.menu_run', { id });
    if (outcome.navigate) {
      navigate(outcome.navigate);
    }
    if (outcome.copy_text && outcome.copy_kind) {
      let ok = false;
      try {
        await navigator.clipboard.writeText(outcome.copy_text);
        ok = true;
      } catch {
        ok = false;
      }
      void rpc('ui.menu_copy_done', { kind: outcome.copy_kind, ok }).catch(() => {});
    }
  } catch {}
}
