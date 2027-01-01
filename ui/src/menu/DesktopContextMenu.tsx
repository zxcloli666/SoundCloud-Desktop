import { memo, useLayoutEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import type { ContextMenuView } from '../core/gen/rpc';
import { ContextMenuContent } from './ContextMenuContent';
import { useContextMenuDismiss } from './useContextMenuDismiss';

const PAD = 8;

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const DesktopContextMenu = memo(function DesktopContextMenu({
  menu,
}: {
  menu: ContextMenuView;
}) {
  const menuRef = useRef<HTMLDivElement | null>(null);
  useContextMenuDismiss(menuRef);

  useLayoutEffect(() => {
    const el = menuRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const mw = rect.width || 240;
    const mh = rect.height || 260;
    const vw = window.innerWidth;
    const vh = window.innerHeight;

    let left = menu.x;
    let top = menu.above ? menu.y - mh : menu.y;

    if (left + mw > vw - PAD) left = Math.max(PAD, menu.x - mw);
    if (left + mw > vw - PAD) left = Math.max(PAD, vw - mw - PAD);
    if (left < PAD) left = PAD;

    if (top + mh > vh - PAD) top = Math.max(PAD, menu.y - mh);
    if (top + mh > vh - PAD) top = Math.max(PAD, vh - mh - PAD);
    if (top < PAD) top = PAD;

    el.style.left = `${left}px`;
    el.style.top = `${top}px`;
    el.style.visibility = 'visible';
  }, [menu.x, menu.y, menu.above]);

  return createPortal(
    <div
      ref={menuRef}
      role="menu"
      aria-label={menu.header.title}
      data-ui="context-menu"
      className="ui-menu tcm-menu"
      style={{ left: '-9999px', top: '-9999px', visibility: 'hidden' }}
      onContextMenu={(e) => e.preventDefault()}
    >
      <ContextMenuContent menu={menu} />
    </div>,
    portalRoot(),
  );
});
