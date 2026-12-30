import { NY_2027_COPY } from './copy';
import type { PromoShowcaseSpec } from './types';

export const NY_2027_STAR_BOX_PROMO: PromoShowcaseSpec = {
  id: 'ny-2027-star-box',
  startsAt: 1_798_578_000,
  endsAt: 1_799_182_799,
  theme: 'newyear',
  effect: {
    kind: 'snow',
    density: 1,
    speed: 1,
    wind: 0.28,
  },
  visual: {
    kind: 'star-box-3d',
    boxTheme: 'newyear',
    interactive3d: true,
  },
  copy: NY_2027_COPY,
  primaryAction: { kind: 'star-box' },
  secondaryAction: { kind: 'star-buy' },
  dismissible: true,
};
