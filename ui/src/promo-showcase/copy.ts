import copyData from './copy.json';
import type { PromoCopy, PromoLocale } from './types';

export type PromoChromeCopy = {
  until: string;
  left: string;
  close: string;
  boxLabel: string;
};

export const NY_2027_COPY: Record<PromoLocale, PromoCopy> = copyData.ny2027;

export const PROMO_CHROME: Record<PromoLocale, PromoChromeCopy> = copyData.chrome;
