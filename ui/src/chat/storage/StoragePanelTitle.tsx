import type { ReactNode } from 'react';

export function StoragePanelTitle({ icon, title }: { icon: ReactNode; title: string }) {
  return (
    <div className="ch-sto-ptitle">
      <span className="ch-sto-ptitle__ico">{icon}</span>
      <h2 className="ch-sto-ptitle__text">{title}</h2>
    </div>
  );
}
