import { memo } from 'react';
import { useMobileUi } from '../core';
import { useVoiceUiPort } from './uiPort';
import { VoiceIsland } from './VoiceIsland';

export const VoiceHost = memo(function VoiceHost() {
  const mobile = useMobileUi();
  useVoiceUiPort();
  return mobile ? null : <VoiceIsland />;
});
