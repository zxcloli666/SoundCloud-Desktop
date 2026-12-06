import type { ComponentType } from 'react';
import type { VoiceId } from '../../core/gen/rpc';
import { DeepMark } from './DeepMark';
import { GemMark } from './GemMark';
import { HeartMark } from './HeartMark';
import { LoliMark } from './LoliMark';
import type { MarkProps } from './mark';

export const MARKS: Record<VoiceId, ComponentType<MarkProps>> = {
  loli: LoliMark,
  moriarty: DeepMark,
  af_heart: HeartMark,
  am_michael: GemMark,
};

export type { MarkProps };
export { DeepMark, GemMark, HeartMark, LoliMark };
