import type { ReactNode } from 'react';
import './HostStatus.css';

export function IconTile({ children }: { children: ReactNode }) {
  return <div className="hs-icon-tile">{children}</div>;
}
