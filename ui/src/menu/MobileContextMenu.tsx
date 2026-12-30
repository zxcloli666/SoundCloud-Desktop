import { memo, useRef } from 'react';
import type { ContextMenuView } from '../core/gen/rpc';
import { MobileSheet } from '../ui';
import { ContextMenuContent } from './ContextMenuContent';
import { closeMenu } from './contextMenuActions';
import { useContextMenuDismiss } from './useContextMenuDismiss';

export const MobileContextMenu = memo(function MobileContextMenu({
  menu,
  open,
  onClosed,
}: {
  menu: ContextMenuView;
  open: boolean;
  onClosed: () => void;
}) {
  const menuRef = useRef<HTMLDivElement | null>(null);
  useContextMenuDismiss(menuRef);

  return (
    <MobileSheet
      open={open}
      onClose={closeMenu}
      onClosed={onClosed}
      panelRef={menuRef}
      panelClassName="ui-menu tcm-menu tcm-sheet__panel"
      role="menu"
      ariaLabel={menu.header.title}
      dataUi="context-menu"
      rootDataUi="context-menu-sheet"
      zIndex={120}
      expandedClassName="is-full"
      panelProps={{ onContextMenu: (e) => e.preventDefault() }}
    >
      <ContextMenuContent menu={menu} />
    </MobileSheet>
  );
});
