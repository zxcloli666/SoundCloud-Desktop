import { memo, useEffect, useState } from 'react';
import { useMobileUi, useSlice } from '../core';
import type { ContextMenuView } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { DesktopContextMenu } from './DesktopContextMenu';
import { MobileContextMenu } from './MobileContextMenu';
import './TrackContextMenu.css';

const TrackContextMenuInner = memo(function TrackContextMenuInner() {
  const menu = useSlice('ui.context_menu', (m) => m ?? null);
  const mobile = useMobileUi();
  const [shown, setShown] = useState<ContextMenuView | null>(menu ?? null);
  useEffect(() => {
    if (menu) setShown(menu);
  }, [menu]);
  const current = menu ?? (mobile ? shown : null);
  if (!current) return null;
  return mobile ? (
    <MobileContextMenu
      key={current.id}
      menu={current}
      open={menu !== null}
      onClosed={() => setShown(null)}
    />
  ) : (
    <DesktopContextMenu key={current.id} menu={current} />
  );
});

export const TrackContextMenuHost = memo(function TrackContextMenuHost() {
  return (
    <ProfileScope id="track-context-menu">
      <TrackContextMenuInner />
    </ProfileScope>
  );
});
