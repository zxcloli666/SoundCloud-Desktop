import { navigate } from '../router';

type Listener = (section: string) => void;

let pendingSection: string | null = null;
const listeners = new Set<Listener>();

export function openSettings(section?: string): void {
  if (section) {
    if (listeners.size > 0) {
      pendingSection = null;
      for (const listener of listeners) listener(section);
    } else {
      pendingSection = section;
    }
  }
  navigate('/settings');
}

export function consumePendingSettingsSection(): string | null {
  const next = pendingSection;
  pendingSection = null;
  return next;
}

export function subscribeOpenSettings(listener: Listener): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}
