import type { PointerField, PromoEffectConfig } from '../types';

export type EffectRuntime = {
  width: number;
  height: number;
  isLight: boolean;
  quality: number;
};

export type EffectScene = {
  resize: (width: number, height: number) => void;
  step: (dt: number, elapsed: number, pointer: PointerField) => void;
  draw: (ctx: CanvasRenderingContext2D) => void;
};

export type EffectFactory = (config: PromoEffectConfig, runtime: EffectRuntime) => EffectScene;
