import { memo, type ReactNode } from 'react';
import { usePlatform } from '../core';

export const DesktopOnly = memo(function DesktopOnly({ children }: { children: ReactNode }) {
  const platform = usePlatform();
  return platform.mobile ? null : children;
});
