export const PROMO_LOCALES = [
  'ru',
  'en',
  'uk',
  'de',
  'es',
  'fr',
  'pt',
  'tr',
  'ko',
  'ar',
  'zh',
] as const;

export type PromoLocale = (typeof PROMO_LOCALES)[number];

export type PromoTheme = 'newyear' | 'sale' | 'spring' | 'cyber' | 'gold' | 'custom';

export type PromoEffectKind = 'snow' | 'confetti' | 'sparks' | 'petals' | 'stars' | 'none';

export type PromoVisualKind = 'star-box-3d' | 'none';

export type PromoBoxTheme = 'newyear' | 'pink_y2k' | 'noir_gold' | 'cyber';

export type PromoEffectConfig = {
  kind: PromoEffectKind;
  density?: number;
  speed?: number;
  wind?: number;
  tint?: string;
};

export type PromoVisualConfig = {
  kind: PromoVisualKind;
  boxTheme?: PromoBoxTheme;
  interactive3d?: boolean;
};

export type PromoAction =
  | { kind: 'star-box' }
  | { kind: 'star-buy' }
  | { kind: 'route'; route: string };

export type PromoTarget = {
  minAppVersion?: string;
  starOnly?: boolean;
  nonStarOnly?: boolean;
};

export type PromoCopy = {
  badge: string;
  title: string;
  subtitle: string;
  primaryCta: string;
  secondaryCta?: string;
};

export type PromoLocaleMap = Partial<Record<PromoLocale, PromoCopy>> & {
  en: PromoCopy;
};

export type PromoShowcaseSpec = {
  id: string;
  priority?: number;
  startsAt: number;
  endsAt: number;
  theme: PromoTheme;
  accent?: string;
  bgFrom?: string;
  bgTo?: string;
  effect: PromoEffectConfig;
  visual: PromoVisualConfig;
  copy: PromoLocaleMap;
  primaryAction: PromoAction;
  secondaryAction?: PromoAction;
  dismissible?: boolean;
  target?: PromoTarget;
};

export type PointerField = {
  x: number;
  y: number;
  nx: number;
  ny: number;
  vx: number;
  vy: number;
  inside: boolean;
  boxHover: boolean;
};
