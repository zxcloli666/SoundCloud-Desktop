import { memo } from 'react';
import { useVoiceUiPort } from './uiPort';
import { VoiceIsland } from './VoiceIsland';

export const VoiceHost = memo(function VoiceHost() {
  useVoiceUiPort();
  return <VoiceIsland />;
});
