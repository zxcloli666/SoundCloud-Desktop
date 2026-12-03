import { Profiler, type ReactNode } from 'react';

export type ProfileEntry = {
  id: string;
  phase: 'mount' | 'update' | 'nested-update';
  actualDuration: number;
  commitTime: number;
};

type ProfileStore = {
  entries: ProfileEntry[];
  counts: Record<string, number>;
  reset: () => void;
};

declare global {
  interface Window {
    __SCD_PROFILE__?: ProfileStore;
  }
}

const enabled =
  typeof window !== 'undefined' && new URLSearchParams(window.location.search).has('profile');

function store(): ProfileStore {
  if (!window.__SCD_PROFILE__) {
    const data: ProfileStore = {
      entries: [],
      counts: {},
      reset: () => {
        data.entries.length = 0;
        data.counts = {};
      },
    };
    window.__SCD_PROFILE__ = data;
  }
  return window.__SCD_PROFILE__;
}

function record(
  id: string,
  phase: 'mount' | 'update' | 'nested-update',
  actualDuration: number,
  _baseDuration: number,
  _startTime: number,
  commitTime: number,
) {
  const s = store();
  s.entries.push({ id, phase, actualDuration, commitTime });
  s.counts[id] = (s.counts[id] ?? 0) + 1;
}

export function ProfileScope({ id, children }: { id: string; children: ReactNode }) {
  if (!enabled) return <>{children}</>;
  store();
  return (
    <Profiler id={id} onRender={record}>
      {children}
    </Profiler>
  );
}
