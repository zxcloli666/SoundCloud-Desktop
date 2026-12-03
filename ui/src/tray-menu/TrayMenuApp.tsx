import { useEffect } from 'react';
import { rpc } from '../core';

export function TrayMenuApp() {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        void rpc('tray.hide_menu').catch(() => {});
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
    };
  }, []);

  return <div className="tray-menu-shell" data-ui="tray-menu" role="menu" />;
}
