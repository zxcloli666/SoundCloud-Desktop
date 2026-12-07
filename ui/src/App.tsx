import { useEffect } from 'react';
import { connect, setupUiDiag } from './core';
import { AppShell } from './shell/AppShell';

export function App({ deferConnect = false }: { deferConnect?: boolean }) {
  useEffect(() => {
    let raf2 = 0;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const raf1 = requestAnimationFrame(() => {
      raf2 = requestAnimationFrame(() => {
        timer = setTimeout(() => {
          if (deferConnect) connect();
          setupUiDiag();
        }, 0);
      });
    });
    return () => {
      cancelAnimationFrame(raf1);
      if (raf2 !== 0) cancelAnimationFrame(raf2);
      if (timer !== null) clearTimeout(timer);
    };
  }, [deferConnect]);

  return <AppShell />;
}
