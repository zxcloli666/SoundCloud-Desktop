import { starGiftBoxEn } from './en';
import type { starGiftBoxRu } from './ru';

export const starGiftBoxFr: Record<keyof typeof starGiftBoxRu, string> = {
  ...starGiftBoxEn,
  gbBannerBtn: 'Créer une STAR BOX',
  gbTabBuild: 'Créer une STAR BOX',
  gbTabMine: 'Mes cadeaux',
  gbTabOpen: 'Ouvrir un cadeau',
  gbTabHer: 'Pour elle',
  gbTabHim: 'Pour lui',
  gbTabWinter: 'Hiver',
  gbTabLegendary: 'Légendaires',
  gbTabAll: 'Tous',
  gbCopyLink: 'Copier le lien',
  gbOpenNow: 'Ouvrir le cadeau',
  gbClaimBtn: 'Récupérer le cadeau',
  gbEquipNow: 'Équiper le tag',
};
