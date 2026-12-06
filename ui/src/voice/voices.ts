import type { MessageKey } from '../i18n';
import loliImage from './avatars/loli.jpg';
import moriartyImage from './avatars/moriarty.jpg';

export interface VoiceInfo {
  id: string;
  nameKey: MessageKey;
  glow: string;
  image?: string;
}

export const VOICES: readonly VoiceInfo[] = [
  { id: 'loli', nameKey: 'vxVoiceLoli', glow: '#fecdd3', image: loliImage },
  { id: 'moriarty', nameKey: 'vxVoiceMoriarty', glow: '#f59e0b', image: moriartyImage },
  { id: 'af_heart', nameKey: 'vxVoiceAfHeart', glow: '#fb7185' },
  { id: 'am_michael', nameKey: 'vxVoiceAmMichael', glow: '#fcd34d' },
];

export function voiceById(id: string | undefined | null): VoiceInfo {
  return VOICES.find((v) => v.id === id) ?? VOICES[0]!;
}
