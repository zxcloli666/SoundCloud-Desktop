import type { MobileAccess } from './api';

const GO_PLUS = 'high_tier';

export type UqBlock = 'unavailable' | 'not_linked' | 'relink_needed' | 'no_go_plus';

export function uqAccess(access: MobileAccess | null | undefined): MobileAccess | UqBlock {
  if (!access?.available) return 'unavailable';
  if (!access.linked) return 'not_linked';
  if (access.status !== 'active') return 'relink_needed';
  return access.plan === GO_PLUS ? access : 'no_go_plus';
}
