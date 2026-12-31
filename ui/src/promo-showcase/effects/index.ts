import type { PromoEffectConfig, PromoEffectKind } from '../types';
import { createConfettiScene } from './confetti';
import { createPetalsScene } from './petals';
import { createSnowScene } from './snow';
import { createSparksScene } from './sparks';
import { createStarsScene } from './stars';
import type { EffectFactory, EffectRuntime, EffectScene } from './types';

export const EFFECT_REGISTRY: Record<Exclude<PromoEffectKind, 'none'>, EffectFactory> = {
  snow: createSnowScene,
  sparks: createSparksScene,
  confetti: createConfettiScene,
  petals: createPetalsScene,
  stars: createStarsScene,
};

export function createEffectScene(
  config: PromoEffectConfig,
  runtime: EffectRuntime,
): EffectScene | null {
  if (config.kind === 'none') return null;
  const factory = EFFECT_REGISTRY[config.kind];
  return factory ? factory(config, runtime) : null;
}
