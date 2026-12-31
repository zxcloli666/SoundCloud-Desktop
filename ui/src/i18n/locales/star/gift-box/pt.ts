import { starGiftBoxEn } from './en';
import type { starGiftBoxRu } from './ru';

export const starGiftBoxPt: Record<keyof typeof starGiftBoxRu, string> = {
  ...starGiftBoxEn,
  gbBannerBtn: 'Montar STAR BOX',
  gbTabBuild: 'Montar STAR BOX',
  gbTabMine: 'Meus presentes',
  gbTabOpen: 'Abrir presente',
  gbTabHer: 'Para ela',
  gbTabHim: 'Para ele',
  gbTabWinter: 'Inverno',
  gbTabLegendary: 'Lendários',
  gbTabAll: 'Todos',
  gbCopyLink: 'Copiar link',
  gbOpenNow: 'Abrir presente',
  gbClaimBtn: 'Resgatar presente',
  gbEquipNow: 'Equipar tag',
};
