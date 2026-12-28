import { starGiftBoxEn } from './en';
import type { starGiftBoxRu } from './ru';

export const starGiftBoxEs: Record<keyof typeof starGiftBoxRu, string> = {
  ...starGiftBoxEn,
  gbBannerBtn: 'Crear STAR BOX',
  gbTabBuild: 'Crear STAR BOX',
  gbTabMine: 'Mis regalos',
  gbTabOpen: 'Abrir regalo',
  gbTabHer: 'Para ella',
  gbTabHim: 'Para él',
  gbTabWinter: 'Invierno',
  gbTabLegendary: 'Legendarios',
  gbTabAll: 'Todos',
  gbCopyLink: 'Copiar enlace',
  gbOpenNow: 'Abrir regalo',
  gbClaimBtn: 'Canjear regalo',
  gbEquipNow: 'Equipar tag',
};
