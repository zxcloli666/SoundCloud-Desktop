import { accessQuery } from './mobile-actions';
import { chooseUq, MOBILE_ACCESS_KEY, type MobileAccess } from './mobile-link/api';
import { queryClient } from './query-client';

export function loadAccess(): Promise<MobileAccess | null> {
  return queryClient.ensureQueryData(accessQuery);
}

export async function setUqOptIn(optIn: boolean): Promise<boolean> {
  const before = queryClient.getQueryData<MobileAccess | null>(MOBILE_ACCESS_KEY);
  if (!before) return false;
  await queryClient.cancelQueries({ queryKey: MOBILE_ACCESS_KEY });
  queryClient.setQueryData<MobileAccess>(MOBILE_ACCESS_KEY, { ...before, uqOptIn: optIn });
  try {
    queryClient.setQueryData(MOBILE_ACCESS_KEY, await chooseUq(optIn));
    return true;
  } catch {
    queryClient.setQueryData(MOBILE_ACCESS_KEY, before);
    void queryClient.invalidateQueries({ queryKey: MOBILE_ACCESS_KEY });
    return false;
  }
}
