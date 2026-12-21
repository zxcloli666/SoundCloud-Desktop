import { memo } from 'react';
import { usePageVisible, useSlice } from '../core';

export const ChatsGlow = memo(function ChatsGlow() {
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  if (!visible || perf === 'light') return null;
  return (
    <div
      aria-hidden="true"
      className="ch-glow"
      style={{ opacity: perf === 'beauty' ? 0.9 : 0.6 }}
    />
  );
});
