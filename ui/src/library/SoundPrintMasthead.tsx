import { memo } from 'react';
import { useMobileUi } from '../core';
import { DesktopSoundPrintMasthead } from './DesktopSoundPrintMasthead';
import { MobileSoundPrintMasthead } from './MobileSoundPrintMasthead';
import './SoundPrintMasthead.css';

export { SoundprintBars } from './SoundprintBars';

export const SoundPrintMasthead = memo(function SoundPrintMasthead({
  showSoundprint = true,
}: {
  showSoundprint?: boolean;
} = {}) {
  const mobile = useMobileUi();
  return mobile ? (
    <MobileSoundPrintMasthead />
  ) : (
    <DesktopSoundPrintMasthead showSoundprint={showSoundprint} />
  );
});
