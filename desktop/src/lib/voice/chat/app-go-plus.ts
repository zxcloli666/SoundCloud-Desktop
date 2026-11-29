import { uqAccess } from '../../mobile-link/go-plus';
import { loadAccess, setUqOptIn } from '../../mobile-uq';
import type { GoPlusUq } from './ports';

async function currentAccess() {
  try {
    return uqAccess(await loadAccess());
  } catch {
    return 'failed' as const;
  }
}

export async function goPlusUq(on: boolean | null): Promise<GoPlusUq> {
  const access = await currentAccess();
  if (typeof access === 'string') return { state: access };
  if (on === null || on === access.uqOptIn) return { state: 'ok', on: access.uqOptIn };
  return (await setUqOptIn(on)) ? { state: 'ok', on } : { state: 'failed' };
}
