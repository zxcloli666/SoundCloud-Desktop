import type { VoiceId } from '../core/gen/rpc';
import type { MessageKey } from '../i18n';
import loliImage from './avatars/loli.jpg';
import moriartyImage from './avatars/moriarty.jpg';

export interface VoiceInfo {
  id: VoiceId;
  nameKey: MessageKey;
  glow: string;
  image?: string;
}

export const VOICES: Record<VoiceId, VoiceInfo> = {
  loli: { id: 'loli', nameKey: 'vxVoiceLoli', glow: '#fecdd3', image: loliImage },
  moriarty: { id: 'moriarty', nameKey: 'vxVoiceMoriarty', glow: '#f59e0b', image: moriartyImage },
  af_heart: { id: 'af_heart', nameKey: 'vxVoiceAfHeart', glow: '#fb7185' },
  am_michael: { id: 'am_michael', nameKey: 'vxVoiceAmMichael', glow: '#fcd34d' },
};

export function voiceById(id: VoiceId): VoiceInfo {
  return VOICES[id];
}
