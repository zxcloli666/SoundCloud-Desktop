import { memo } from 'react';
import { useMobileUi } from '../core';
import { DesktopNowPlayingBar } from './DesktopNowPlayingBar';
import { MobileNowPlayingDock } from './MobileNowPlayingDock';
import './NowPlayingBar.css';
import './PlayerParts.css';

export const NowPlayingBar = memo(function NowPlayingBar({
  homeHidden = false,
}: {
  homeHidden?: boolean;
} = {}) {
  const mobile = useMobileUi();
  return mobile ? <MobileNowPlayingDock homeHidden={homeHidden} /> : <DesktopNowPlayingBar />;
});
